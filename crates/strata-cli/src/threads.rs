use strata_core::{
    graph,
    pilot::{crossings, Pilot, Profile},
    Game,
};

#[derive(Default)]
struct Counts {
    turns: u64,
    decisions: usize,
    opened: usize,
    turned: usize,
    tied: usize,
}

impl Counts {
    fn rate(&self, n: usize) -> f64 {
        if self.turns == 0 {
            0.
        } else {
            100. * n as f64 / self.turns as f64
        }
    }

    fn hooks(&self) -> f64 {
        self.rate(self.opened + self.turned + self.tied)
    }

    fn print(&self, name: &str, runs: usize) {
        let mean = |n: usize| n as f64 / runs as f64;
        println!(
            "| {name} | {:.1} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} |",
            self.turns as f64 / runs as f64,
            mean(self.opened),
            mean(self.turned),
            mean(self.tied),
            self.hooks(),
            mean(self.decisions),
            self.rate(self.decisions)
        );
    }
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
                game.step(cmd);
                let s = &game.state;
                let added = s.run.decisions.len() - before;
                let buckets = [&mut m.acts[act], &mut m.chimes[chimes]];
                let found = if added > 0 {
                    graph::threads(s)
                } else {
                    Vec::new()
                };
                for b in buckets {
                    b.turns += s.turn - turn;
                    b.decisions += added;
                    for f in &found {
                        b.opened += usize::from(f.opened >= before);
                        b.turned += usize::from(f.turned.is_some_and(|i| i >= before));
                        b.tied += usize::from(f.tied.is_some_and(|i| i >= before));
                    }
                }
            }
            assert_eq!(game.state.turn, end.turns);
            m.runs += 1;
        }
    }
    m
}

pub fn report(seeds: &[u64], heed: bool) {
    let m = measure(seeds, heed);
    println!("{} runs, seeds {seeds:?}, heed {heed}\n", m.runs);
    println!("| Stage | Turns | Opened | Turned | Tied | Hooks/100 | Decisions | Decisions/100 |");
    println!("|---|---:|---:|---:|---:|---:|---:|---:|");
    for (name, b) in ["Act I", "Act II", "Act III"].into_iter().zip(&m.acts) {
        b.print(name, m.runs);
    }
    for (i, b) in m.chimes.iter().enumerate() {
        b.print(&format!("Heard {i}"), m.runs);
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

#[test]
fn crescendo_rises_or_holds_across_acts() {
    let ord = measure(&[42, 7, 1234], false);
    let heed = measure(&[42, 7, 1234], true);
    for m in [&ord, &heed] {
        assert_eq!(m.runs, 15);
        let hooks = m.acts.each_ref().map(Counts::hooks);
        let decs = m.acts.each_ref().map(|c| c.rate(c.decisions));
        assert!(
            hooks[0] <= hooks[1] && hooks[1] <= hooks[2],
            "hooks/100 fell across acts: {hooks:?}"
        );
        assert!(
            decs[0] <= decs[1] && decs[1] <= decs[2],
            "decisions/100 fell across acts: {decs:?}"
        );
        let totals = |b: &[Counts]| {
            b.iter().fold([0u64; 5], |mut sum, c| {
                for (n, value) in sum.iter_mut().zip([
                    c.turns,
                    c.opened as u64,
                    c.turned as u64,
                    c.tied as u64,
                    c.decisions as u64,
                ]) {
                    *n += value;
                }
                sum
            })
        };
        assert_eq!(totals(&m.acts), totals(&m.chimes));
    }
}
