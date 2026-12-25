//! The graph names answers by the same address the save uses. We never
//! infer an answer from a flag, a visible choice or the title of a mark.
use alloc::{string::String, vec::Vec};
use super::{graph, seed, Anchor, Graph, Target};
use crate::distinctive::Distinctive;
use crate::state::{Decision, GameState, Heard};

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

/// Something the traveller did not see for herself, told by one who was there and by one
/// who was not. `local` is the first one's version of it and `away` the second's.
#[derive(Clone, Debug, Default)]
pub struct Accounts {
    pub asked: String,
    pub home: String,
    pub abroad: String,
    /// The one abroad, once news has gone round.
    pub late: String,
}

/// What a companion of one nature makes of it, when it leads and has been raised.
#[derive(Clone, Debug)]
pub struct Part {
    pub nature: Distinctive,
    pub answer: Answer,
    pub line: String,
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
    pub accounts: Option<Accounts>,
    pub parts: Vec<Part>,
    /// Two conversations about what it means. Nothing decides between them.
    pub differ: Vec<String>,
}

/// `hub/node/answer`, with several answers between commas.
fn parse_answers(g: &Graph, addr: &str) -> Result<Vec<Answer>, String> {
    let bad = || format!("bad thread answer {addr}");
    let (hub, rest) = addr.split_once('/').ok_or_else(bad)?;
    let (node, indices) = rest.split_once('/').ok_or_else(bad)?;
    let choices = &g.hub(hub).and_then(|h| h.node(node)).ok_or_else(bad)?.choices;
    indices
        .split(',')
        .map(|index| {
            let choice = index.parse::<usize>().map_err(|_| bad())?;
            if choices.get(choice).is_none_or(|c| c.target == Target::Leave) {
                return Err(bad());
            }
            Ok(Answer { hub: hub.into(), node: node.into(), choice })
        })
        .collect()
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
            "asked" | "home" | "abroad" | "late" => {
                let a = t.accounts.get_or_insert_default();
                let line = match key {
                    "asked" => &mut a.asked,
                    "home" => &mut a.home,
                    "abroad" => &mut a.abroad,
                    _ => &mut a.late,
                };
                if !core::mem::replace(line, value.into()).is_empty() {
                    return Err((n, format!("repeated thread line {key}")));
                }
                continue;
            }
            "part" => {
                let (nature, rest) = value.split_once(' ').ok_or((n, format!("bad part {value}")))?;
                let (addr, words) = rest.split_once(' ').ok_or((n, format!("bad part {value}")))?;
                let nature = super::parse::nature(nature).map_err(|e| (n, e))?;
                for answer in parse_answers(g, addr).map_err(|e| (n, e))? {
                    t.parts.push(Part { nature, answer, line: words.into() });
                }
                continue;
            }
            "differ" if t.differ.is_empty() => {
                t.differ = value.split_whitespace().map(String::from).collect();
                let talks = t.differ.iter().all(|id| {
                    g.hub(id).is_some_and(|h| matches!(h.anchor, Anchor::Talk { .. }))
                });
                if t.differ.len() != 2 || !talks {
                    return Err((n, format!("a meaning is for two to talk about: {value}")));
                }
                continue;
            }
            "open" => &mut t.open,
            "turn" => &mut t.turn,
            "tie" => &mut t.tie,
            _ => return Err((n, format!("unknown or repeated thread line {key}"))),
        };
        for addr in value.split_whitespace() {
            answers.extend(parse_answers(g, addr).map_err(|e| (n, e))?);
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
        || t.accounts.as_ref().is_some_and(|a| {
            t.local.is_empty()
                || [&a.asked, &a.home, &a.abroad, &a.late].iter().any(|l| l.is_empty())
                || a.asked.chars().count() > 56
                || a.late.chars().count() > 215
        })
        || t.parts.iter().any(|p| p.line.chars().count() > 215)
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
        self.read_from(state, state.run.decisions.iter().enumerate())
    }

    fn read_from<'a>(&'static self, state: &GameState, rows: impl Iterator<Item = (usize, &'a Decision)>) -> Option<FoundThread> {
        let run = &state.run;
        let mut decisions = rows.filter(|(_, d)| !d.unpicked);
        let (opened, first) = decisions.find(|(_, d)| self.open.iter().any(|a| a.matches(d)))?;
        let present = |id: &str| seed::present(state.seed, super::hub_by_id(id).unwrap());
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
    if state.run.decisions.is_empty() { return Vec::new(); }
    // Deal each decision only to threads that mention its hub, retaining
    // its original position and the order of repeated visits.
    let threads = &graph().threads;
    let mut rows = vec![Vec::new(); threads.len()];
    for (i, d) in state.run.decisions.iter().enumerate() {
        if let Some(entry) = super::entry(&d.hub) {
            for &thread in &entry.threads { rows[thread].push((i, d)); }
        }
    }
    let mut found: Vec<_> = threads.iter().zip(rows)
        .filter_map(|(t, row)| t.read_from(state, row.into_iter())).collect();
    // A short list. Keep graph order on ties without the stable sort's 4 KiB scratch.
    for i in 1..found.len() {
        let at = found[..i].partition_point(|t| t.opened <= found[i].opened);
        found[at..=i].rotate_right(1);
    }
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

/// Keeps who said what about a question, the first time each version of it is given.
/// Neither version puts out the other.
pub(crate) fn keep_account(s: &mut GameState, thread: &Thread, telling: &str, who: &str) {
    if s.run.heard.iter().any(|h| h.thread == thread.id && h.telling == telling) {
        return;
    }
    s.run.heard.push(Heard {
        thread: thread.id.clone(),
        telling: telling.into(),
        who: who.into(),
        map: s.player.map_id.clone(),
    });
}

/// A companion's part is kept under the name of whoever was in front.
pub(super) fn overhear(s: &mut GameState) {
    let Some(last) = s.run.decisions.last() else { return };
    let found = graph().threads.iter().find_map(|t| {
        Some((t, t.parts.iter().find(|p| p.answer.matches(last))?))
    });
    if let (Some((t, p)), Some(c)) = (found, crate::raising::lead(s)) {
        let who = crate::species::species_by_id(c.species_id).slug;
        keep_account(s, t, p.nature.name(), who);
    }
}

impl Thread {
    /// The words of a kept account. A save can hold a name this graph does not.
    pub fn telling(&self, key: &str) -> Option<&str> {
        match key {
            "home" => Some(&self.local),
            "away" => Some(&self.away),
            "late" => Some(&self.accounts.as_ref()?.late),
            _ => self.parts.iter().find(|p| p.nature.name() == key).map(|p| p.line.as_str()),
        }
    }
}
