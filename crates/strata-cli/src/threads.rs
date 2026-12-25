use strata_core::{
    graph::{self, Anchor, Choice, Hub, Node},
    pilot::{crossings, Pilot, Profile},
    Game,
};

/// What one stage of a journey held. A hook is an answer that touches a thread, however
/// many it touches. A decision is a fork whose ways differ.
///
/// The old way of counting is kept beside it, so that the earlier tables can be read. It
/// took a hook for every thread touched, so one answer that tied nine threads was nine, and
/// it took every answer for a decision.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
struct Counts {
    turns: u64,
    opened: usize,
    turned: usize,
    tied: usize,
    hooks: usize,
    decisions: usize,
    old_hooks: usize,
    old_decisions: usize,
}

/// Where a thread's opening, turning and tying answers stand in the run's decisions.
type Found = (usize, Option<usize>, Option<usize>);

impl Counts {
    /// Counts the answer at `at`, given every thread as it stands after it.
    fn answer(&mut self, at: usize, found: &[Found], idle: bool) {
        let opened = found.iter().filter(|f| f.0 == at).count();
        let turned = found.iter().filter(|f| f.1 == Some(at)).count();
        let tied = found.iter().filter(|f| f.2 == Some(at)).count();
        self.opened += usize::from(opened > 0);
        self.turned += usize::from(turned > 0);
        self.tied += usize::from(tied > 0);
        self.hooks += usize::from(opened + turned + tied > 0);
        self.decisions += usize::from(!idle);
        self.old_hooks += opened + turned + tied;
        self.old_decisions += 1;
    }

    fn rate(&self, n: usize) -> f64 {
        if self.turns == 0 {
            0.
        } else {
            100. * n as f64 / self.turns as f64
        }
    }

    fn add(self, o: Self) -> Self {
        Self {
            turns: self.turns + o.turns,
            opened: self.opened + o.opened,
            turned: self.turned + o.turned,
            tied: self.tied + o.tied,
            hooks: self.hooks + o.hooks,
            decisions: self.decisions + o.decisions,
            old_hooks: self.old_hooks + o.old_hooks,
            old_decisions: self.old_decisions + o.old_decisions,
        }
    }
}

/// Nothing hangs on this one: each of the ways offered leads to the same place and does the
/// same. Declining a conversation is a way of its own, so a graft's first page always counts
/// when it can be declined.
fn idle(hub: &Hub, node: &Node, offered: &[(usize, &Choice)]) -> bool {
    let declined = node.id == "start" && matches!(&hub.anchor, Anchor::Graft { keep, .. } if keep != "-");
    !declined
        && offered
            .windows(2)
            .all(|w| w[0].1.target == w[1].1.target && w[0].1.effects == w[1].1.effects)
}

#[derive(Default)]
struct Measure {
    acts: [Counts; 3],
    chimes: [Counts; 5],
    runs: usize,
}

fn measure(seeds: &[u64], heed: bool) -> Measure {
    let mut m = Measure::default();
    for &seed in seeds {
        for profile in Profile::ALL {
            if profile == Profile::Random {
                continue;
            }
            let mut pilot = Pilot::new(seed, profile);
            pilot.heeds = heed;
            let end = pilot.run().expect("pilot must finish");
            // Replay so measuring cannot change pilot choices or the ordinary step path.
            let mut game = Game::new(seed);
            for cmd in pilot.trace {
                let s = &game.state;
                let act = s.current_beat.act_number() as usize - 1;
                let chimes = s.player.chimes.len();
                let turn = s.turn;
                let before = s.run.decisions.len();
                let nothing_on_it = graph::active_node(s)
                    .is_some_and(|(h, n)| idle(h, n, &graph::available(s, n)));
                game.step(cmd);
                let s = &game.state;
                let added = s.run.decisions.len() - before;
                assert!(added <= 1, "one command, one answer");
                let mut now = Counts { turns: s.turn - turn, ..Counts::default() };
                if added == 1 {
                    let found: Vec<Found> =
                        graph::threads(s).iter().map(|f| (f.opened, f.turned, f.tied)).collect();
                    now.answer(before, &found, nothing_on_it);
                }
                m.acts[act] = m.acts[act].add(now);
                m.chimes[chimes] = m.chimes[chimes].add(now);
            }
            assert_eq!(game.state.turn, end.turns);
            m.runs += 1;
        }
    }
    m
}

pub fn report(seeds: &[u64], heed: bool) {
    let m = measure(seeds, heed);
    let stages: Vec<(String, &Counts)> = ["Act I", "Act II", "Act III"]
        .map(String::from)
        .into_iter()
        .zip(&m.acts)
        .chain(m.chimes.iter().enumerate().map(|(i, b)| (format!("Heard {i}"), b)))
        .collect();
    let mean = |n: usize| n as f64 / m.runs as f64;
    println!("{} runs, seeds {seeds:?}, heed {heed}\n", m.runs);
    println!("Answers that open, turn or tie a thread, and forks whose ways differ.\n");
    println!("| Stage | Turns | Opening | Turning | Tying | Hooks | Hooks/100 | Decisions | Decisions/100 |");
    println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|");
    for (name, b) in &stages {
        println!(
            "| {name} | {:.1} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} |",
            b.turns as f64 / m.runs as f64,
            mean(b.opened), mean(b.turned), mean(b.tied),
            mean(b.hooks), b.rate(b.hooks), mean(b.decisions), b.rate(b.decisions),
        );
    }
    println!("\nCounted the old way: every thread touched, and every answer.\n");
    println!("| Stage | Hooks/100 | Decisions/100 |");
    println!("|---|---:|---:|");
    for (name, b) in &stages {
        println!("| {name} | {:.2} | {:.2} |", b.rate(b.old_hooks), b.rate(b.old_decisions));
    }
    println!("\nCrossings");
    for (from, to, gift, flags) in crossings() {
        let asks = gift
            .into_iter()
            .map(|g| g.name())
            .chain(flags)
            .map(|f| match f {
                "excubitor_open" => "excubitor_open (four chimes and the traded key)",
                other => other,
            })
            .collect::<Vec<_>>();
        println!("{from} -> {to}  {}", asks.join(" + "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The case the review found: one answer that tied nine threads was nine hooks.
    #[test]
    fn an_answer_is_one_hook_however_many_threads_it_touches() {
        let mut c = Counts::default();
        c.answer(7, &[(1, None, Some(7)); 9], false);
        assert_eq!((c.hooks, c.tied, c.old_hooks), (1, 1, 9));
        // It ties one, turns another and opens a third, and is still one answer.
        c.answer(8, &[(8, None, None), (1, Some(8), None), (2, Some(3), Some(8))], false);
        assert_eq!((c.hooks, c.opened, c.turned, c.tied, c.old_hooks), (2, 1, 1, 2, 12));
        // What was touched earlier is not touched again.
        c.answer(9, &[(8, None, None), (1, Some(8), None)], true);
        assert_eq!((c.hooks, c.decisions, c.old_decisions), (2, 2, 3));
    }

    #[test]
    fn a_fork_whose_ways_do_not_differ_is_no_decision() {
        let is_idle = |hub: &str, node: &str| {
            let h = graph::graph().hub(hub).unwrap();
            let n = h.node(node).unwrap();
            idle(h, n, &n.choices.iter().enumerate().collect::<Vec<_>>())
        };
        // Both ways go to the same page, and neither does anything.
        assert!(is_idle("root_door", "pull"));
        assert!(is_idle("mentor_leave", "come"));
        // The same page, and different effects; the same effects, and different pages.
        assert!(!is_idle("star_gap", "gap_watch"));
        assert!(!is_idle("root_door", "pull_check"));
        assert!(!is_idle("root_door", "start"));
        // A conversation can be declined, and a handoff cannot. Its two ways do differ.
        assert!(!is_idle("lost_line", "start"));
        assert!(!is_idle("carry_dust", "start"));
        // One way on is not a fork.
        assert!(is_idle("loose_gate", "through"));
    }

    /// Whatever the figures are, they have to add up. Nothing here says what they should be.
    #[test]
    fn the_acts_and_the_chimes_are_the_same_journeys() {
        for heed in [false, true] {
            let m = measure(&[42, 7, 1234], heed);
            assert_eq!(m.runs, 15);
            let sum = |b: &[Counts]| b.iter().copied().fold(Counts::default(), Counts::add);
            let all = sum(&m.acts);
            assert_eq!(all, sum(&m.chimes));
            assert!(all.hooks <= all.opened + all.turned + all.tied);
            assert!(all.hooks < all.old_hooks && all.decisions < all.old_decisions);
        }
    }
}
