//! The last audit, phase 9. It reads the whole game for anything told too
//! soon, and it listens for one more thing: any voice that claims to know how
//! it all fits. The journey itself is read in order by `tests/fog.test.js`;
//! this is the whole surface, static, act by act.

use std::collections::BTreeMap;

use strata_core::graph::{self, graph, Anchor};
use strata_core::{folk, World};

/// What the shore may not hear yet. The same list the fog keeps to.
const EARLY: &[&str] = &[
    "mola",
    "great sleeper",
    "out of tune",
    "too deeply",
    "wake her",
    "waking chord",
    "quiet rim",
    "four-chime lock",
];

/// One more thing the audit listens for: nobody knows how it all fits.
const KNOWS_IT_ALL: &[&str] = &[
    "how it all",
    "what it all",
    "why it all",
    "it all makes",
    "it all fits",
    "it all comes together",
    "the whole point",
    "the whole reason",
    "the whole answer",
    "the answer to everything",
    "everything happens for",
    "all of it was meant",
    "it was all leading",
    "everything was leading",
    "now i see",
    "now i know",
    "now we know",
    "at last i understand",
    "finally understand",
    "the truth is",
    "the reason is",
    "it was never about",
];

fn chimes_floor(place: &str) -> i32 {
    match place {
        "shallows" | "cottage" | "cairn_study" | "doorstep" | "doorstep_pier" | "grown"
        | "conservatory" => 0,
        "stone" | "loom_vault" => 1,
        "deep" => 2,
        "sky" => 3,
        "quiet_rim" => 4,
        other => panic!("unknown place {other}"),
    }
}

/// The words of one hub: its plain lines, its conditional asides, and what the
/// player says back.
fn spoken(hub: &graph::Hub) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for n in &hub.nodes {
        for l in &n.lines {
            out.push((format!("{}/{}", hub.id, n.id), l.clone()));
        }
        for (_, l) in &n.asides {
            out.push((format!("{}/{}:aside", hub.id, n.id), l.clone()));
        }
        for c in &n.choices {
            let label = c.label.split('[').next().unwrap_or(&c.label).trim().to_string();
            out.push((format!("{}/{}", hub.id, n.id), label));
        }
    }
    out
}

#[test]
fn nothing_is_told_on_a_road_before_that_road_has_earned_it() {
    let world = World::shared();
    // Where each wild species is met first, so its own words know their act.
    let mut pool: BTreeMap<String, i32> = BTreeMap::new();
    for m in world.maps.values() {
        let floor = chimes_floor(&m.id);
        for slug in &m.wild_pool {
            pool.entry(slug.to_string()).and_modify(|f| *f = (*f).min(floor)).or_insert(floor);
        }
    }
    let say = |who: &str, words: &str, floor: i32| {
        let low = words.to_lowercase();
        for word in EARLY {
            if floor < 4 && low.contains(word) {
                panic!("{who} (from {floor} chimes) says '{word}': {words}");
            }
        }
        for word in KNOWS_IT_ALL {
            if low.contains(word) {
                panic!("{who} claims to know how it all fits: {words}");
            }
        }
    };

    for h in &graph().hubs {
        let floor = match &h.anchor {
            Anchor::Mark { map } => chimes_floor(map),
            Anchor::Graft { .. } => graph::hub_map(h).map(chimes_floor).unwrap_or(0),
            // Met in the wild anywhere, so the shore's silence is theirs too.
            Anchor::Creature(id) => {
                let slug = strata_core::species_by_id(*id).slug;
                pool.get(slug).copied().unwrap_or(4)
            }
            Anchor::Talk { person, .. } => {
                folk::home_of(person).map_or(0, |m| chimes_floor(m))
            }
        };
        for (where_, words) in spoken(h) {
            say(&format!("{} at {where_}", h.title), &words, floor);
        }
    }

    // The graph keeps its whispers in the same files, and the whole surface is
    // read here: species, endings, and the fixed story's own words.
    for sp in strata_core::ALL_SPECIES {
        let floor = pool.get(sp.slug).copied().unwrap_or(4);
        for (what, words) in [
            ("field note", sp.field_note),
            ("description", sp.description),
            ("inspect hint", sp.inspect_hint),
            ("attack", sp.attack_line),
            ("befriend", sp.befriend_line),
            ("happy", sp.happy_line),
        ] {
            say(&format!("{} ({what})", sp.name), words, floor);
        }
    }
    for e in &graph().endings {
        // The Roundel hums where you are heading as soon as you lean, and the
        // echo is the first page of the next run: both are heard early.
        say(&format!("{} hum", e.title), &e.hum, 0);
        say(&format!("{} echo", e.title), &e.echo, 0);
        for l in e.homecoming.iter().chain(&e.close).chain([&e.takes]) {
            say(&format!("{} close", e.title), l, 4);
        }
    }
    for gather in &graph().gathers {
        say(&format!("gather {}", gather.id), &gather.line, 0);
    }
    for t in &graph().threads {
        say(&format!("thread {} question", t.id), &t.question, 0);
        say(&format!("thread {} kept", t.id), &t.kept, 0);
        say(&format!("thread {} local", t.id), &t.local, 0);
        say(&format!("thread {} away", t.id), &t.away, 0);
        for p in &t.parts {
            say(&format!("thread {} part", t.id), &p.line, 0);
        }
    }
}

/// The files of the fixed story, read as data: the same list the fog keeps to.
#[test]
fn the_shores_own_files_keep_the_silence() {
    for (name, raw) in [
        ("doorstep.rs", include_str!("../src/doorstep.rs")),
        ("folk.rs", include_str!("../src/folk.rs")),
        ("raising.rs", include_str!("../src/raising.rs")),
        ("roads.rs", include_str!("../src/roads.rs")),
    ] {
        for (n, line) in raw.lines().enumerate() {
            let line = line.trim();
            if line.starts_with("//") || line.is_empty() {
                continue;
            }
            let low = line.to_lowercase();
            for word in EARLY {
                assert!(!low.contains(word), "{name}:{} says '{word}': {line}", n + 1);
            }
            for word in KNOWS_IT_ALL {
                assert!(!low.contains(word), "{name}:{} claims to know it all: {line}", n + 1);
            }
        }
    }
}

/// The one thing the audit listens for, over every word the game says late as
/// well as early: no voice sums the journey up.
#[test]
fn no_voice_claims_to_know_how_it_all_fits() {
    let files: &[(&str, &str)] = &[
        ("grown.graph", include_str!("../assets/graph/grown.graph")),
        ("stone.graph", include_str!("../assets/graph/stone.graph")),
        ("deep.graph", include_str!("../assets/graph/deep.graph")),
        ("sky.graph", include_str!("../assets/graph/sky.graph")),
        ("rim.graph", include_str!("../assets/graph/rim.graph")),
        ("shallows.graph", include_str!("../assets/graph/shallows.graph")),
        ("creatures.graph", include_str!("../assets/graph/creatures.graph")),
        ("roads.graph", include_str!("../assets/graph/roads.graph")),
        ("threads.graph", include_str!("../assets/graph/threads.graph")),
        ("accounts.graph", include_str!("../assets/graph/accounts.graph")),
        ("endings.graph", include_str!("../assets/graph/endings.graph")),
        ("dialogue.rs", include_str!("../src/dialogue.rs")),
        ("folk.rs", include_str!("../src/folk.rs")),
        ("species.rs", include_str!("../src/species.rs")),
        ("state.rs", include_str!("../src/state.rs")),
    ];
    for (name, raw) in files {
        for (n, line) in raw.lines().enumerate() {
            let line = line.trim();
            if line.starts_with("//") || line.is_empty() {
                continue;
            }
            let low = line.to_lowercase();
            for word in KNOWS_IT_ALL {
                assert!(
                    !low.contains(word),
                    "{name}:{} claims to know how it all fits: {line}",
                    n + 1
                );
            }
        }
    }
}
