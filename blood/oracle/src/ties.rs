//! Every way a thread can open, followed until it is tied, over ten thousand seeds. The one who
//! follows is the witness of the core's own test, and not a copy of it.
#![allow(dead_code, unused_imports)]

use strata_core::rng::Rng;

use crate::corpus::{Corpus, TIES};
use crate::seen;

include!("../../../crates/strata-core/tests/threads.rs");

const SEEDS: u64 = 10_000;

/// Where a state is asked about: before the thread opens, once it has, when every keeper has
/// been heard, and when it is tied.
fn stops(t: &'static graph::Thread, a: &Answer, seed: u64) -> Option<Vec<GameState>> {
    let mut s = GameState::new(seed);
    reach_opening(&mut s, a);
    let mut out = vec![s.clone()];
    if !graph::seed::present(seed, graph().hub(&a.hub).unwrap()) {
        return Some(out);
    }
    open(&mut s, a);
    out.push(s.clone());
    let mut late = s.clone();
    for &road in &ROADS[s.player.chimes.len()..] {
        hear(&mut late, road);
    }
    out.push(late);
    if t.read(&s)?.status != ThreadStatus::Tied && !tie(&mut s, &t.tie) {
        return None;
    }
    assert_eq!(t.read(&s)?.status, ThreadStatus::Tied);
    out.push(s);
    Some(out)
}

/// A quarter of the threads. Most seeds come to the same few saves, so each save is sent once
/// with all of its seeds.
pub fn follow(c: &mut Corpus, quarter: usize) {
    for (row, t) in graph().threads.iter().enumerate().filter(|(i, _)| i % 4 == quarter) {
        for a in &t.open {
            for from in (0..SEEDS).step_by(1000) {
                let mut same: BTreeMap<String, (Vec<u64>, String)> = BTreeMap::new();
                for seed in from..from + 1000 {
                    let stops = stops(t, a, seed).unwrap_or_else(|| panic!("{} {a:?} seed {seed}", t.id));
                    c.tied += (stops.len() > 1) as u32;
                    for mut s in stops {
                        let said = seen::tie(&s, t);
                        (s.seed, s.rng) = (0, Rng::new(0));
                        let (seeds, told) = same.entry(serde_json::to_string(&s).unwrap()).or_default();
                        seeds.push(seed);
                        *told += &said;
                    }
                }
                for (save, (seeds, told)) in same {
                    let mut input = Vec::new();
                    for n in [seeds.len() as u64, row as u64].iter().chain(&seeds) {
                        input.extend(n.to_le_bytes());
                    }
                    input.extend(save.as_bytes());
                    c.case("threads followed to a tie", TIES, 0, &input, &[Ok(told.into_bytes())]);
                }
            }
        }
    }
}
