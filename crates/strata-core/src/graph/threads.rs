//! The graph names answers by the same address the save uses. We never
//! infer an answer from a flag, a visible choice or the title of a mark.
use super::{graph, seed, Graph, Target};
use crate::state::{Decision, GameState};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub hub: String,
    pub node: String,
    pub choice: usize,
}

impl Answer {
    pub(super) fn matches(&self, d: &Decision) -> bool {
        self.choice == d.choice && self.node == d.node && self.hub == d.hub
    }
}

#[derive(Clone, Debug, Default)]
pub struct Thread {
    pub id: String,
    pub question: String,
    pub open: Vec<Answer>,
    pub turn: Vec<Answer>,
    pub tie: Vec<Answer>,
    pub kept: String,
    pub say: String,
    pub reply: String,
    pub local: String,
    pub away: String,
}

pub(super) fn parse_thread(
    g: &Graph,
    id: String,
    body: &[(usize, &str)],
    head: usize,
) -> Result<Thread, (usize, String)> {
    if g.threads.iter().any(|t| t.id == id) {
        return Err((head, format!("duplicate thread {id}")));
    }
    let mut t = Thread {
        id,
        ..Thread::default()
    };
    for &(n, line) in body {
        let (key, value) = line
            .split_once(' ')
            .ok_or((n, format!("bad thread line {line}")))?;
        let answers = match key {
            "say" if t.say.is_empty() => {
                t.say = value.into();
                continue;
            }
            "reply" if t.reply.is_empty() => {
                t.reply = value.into();
                continue;
            }
            "local" if t.local.is_empty() => {
                t.local = value.into();
                continue;
            }
            "away" if t.away.is_empty() => {
                t.away = value.into();
                continue;
            }
            "question" if t.question.is_empty() => {
                t.question = value.into();
                continue;
            }
            "kept" if t.kept.is_empty() => {
                t.kept = value.into();
                continue;
            }
            "open" => &mut t.open,
            "turn" => &mut t.turn,
            "tie" => &mut t.tie,
            _ => return Err((n, format!("unknown or repeated thread line {key}"))),
        };
        for addr in value.split_whitespace() {
            let bad = || (n, format!("bad thread answer {addr}"));
            let (hub, rest) = addr.split_once('/').ok_or_else(bad)?;
            let (node, indices) = rest.split_once('/').ok_or_else(bad)?;
            let choices = &g
                .hub(hub)
                .and_then(|h| h.node(node))
                .ok_or_else(bad)?
                .choices;
            for index in indices.split(',') {
                let choice = index.parse::<usize>().map_err(|_| bad())?;
                if choices
                    .get(choice)
                    .is_none_or(|c| c.target == Target::Leave)
                {
                    return Err(bad());
                }
                answers.push(Answer {
                    hub: hub.into(),
                    node: node.into(),
                    choice,
                });
            }
        }
    }
    if !t.question.ends_with('?')
        || t.question.chars().count() > 215
        || t.local.is_empty() != t.away.is_empty()
        || t.say.is_empty() != t.reply.is_empty()
        || t.say.chars().count() > 56
        || t.reply.chars().count() > 215
        || t.kept.is_empty()
        || t.kept.chars().count() > 215
        || t.open.is_empty()
        || t.tie.is_empty()
    {
        return Err((head, format!("incomplete or overlong thread {}", t.id)));
    }
    let mut seen = Vec::new();
    for a in t.open.iter().chain(&t.turn).chain(&t.tie) {
        if seen.contains(&a) {
            return Err((head, format!("repeated answer in {}", t.id)));
        }
        seen.push(a);
    }
    Ok(t)
}

#[derive(Debug, PartialEq, Eq)]
pub enum ThreadStatus {
    Loose,
    Tied,
    GoneBy,
}

/// Indices into run.decisions keep the place of discovery and the order
/// of events even when an old answer has been unpicked.
#[derive(Debug)]
pub struct FoundThread {
    pub thread: &'static Thread,
    pub opened: usize,
    pub turned: Option<usize>,
    pub tied: Option<usize>,
    pub status: ThreadStatus,
}

impl Thread {
    pub fn read(&'static self, state: &GameState) -> Option<FoundThread> {
        let run = &state.run;
        let mut decisions = run
            .decisions
            .iter()
            .enumerate()
            .filter(|(_, d)| !d.unpicked);
        let (opened, first) = decisions.find(|(_, d)| self.open.iter().any(|a| a.matches(d)))?;
        let present = |id: &str| seed::present(state.seed, graph().hub(id).unwrap());
        if !present(&first.hub) || !self.tie.iter().any(|a| present(&a.hub)) {
            return None;
        }
        let mut turned = None;
        let mut tied = None;
        for (i, d) in decisions {
            if self.tie.iter().any(|a| a.matches(d)) && present(&d.hub) {
                tied = Some(i);
                break;
            }
            if turned.is_none() && self.turn.iter().any(|a| a.matches(d)) && present(&d.hub) {
                turned = Some(i);
            }
        }
        let status = if tied.is_some() {
            ThreadStatus::Tied
        } else if self
            .tie
            .iter()
            .any(|a| !run.closed.contains(&a.hub) && present(&a.hub))
        {
            ThreadStatus::Loose
        } else {
            ThreadStatus::GoneBy
        };
        Some(FoundThread {
            thread: self,
            opened,
            turned,
            tied,
            status,
        })
    }
}

pub fn threads(state: &GameState) -> Vec<FoundThread> {
    let mut found: Vec<_> = graph()
        .threads
        .iter()
        .filter_map(|t| t.read(state))
        .collect();
    found.sort_by_key(|t| t.opened);
    found
}

/// Only the decision that actually ties the thread pays. Meetings and
/// discoveries share one spare hour, however many come before a rest.
pub(super) fn reward(s: &mut GameState) {
    let last = s.run.decisions.len() - 1;
    for t in &graph().threads {
        if t.tie.iter().any(|a| a.matches(&s.run.decisions[last]))
            && t.read(s).is_some_and(|f| f.tied == Some(last))
            && s.run.rewarded.insert(t.id.clone())
        {
            // One hour of headroom to begin with, one more per chime.
            // Count the sanctuary too. Spending on roads cannot reset the cap.
            let trained: u32 = s.party.iter().chain(&s.sanctuary)
                .map(|c| c.lessons_taken()).sum();
            if !s.lesson_due && trained.max(s.run.seeking_hours) <= s.player.chimes.len() as u32 {
                s.run.seeking_hours += 1;
                s.lesson_due = true;
            }
            s.remember_here("tied", &t.id);
            let country = crate::folk::country(&s.player.map_id);
            let known = s.run.standing.entry(country.into()).or_default();
            *known = (*known + 1).clamp(1, 9);
        }
    }
}
