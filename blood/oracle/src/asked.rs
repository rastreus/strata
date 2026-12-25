//! The world, the graph, the roads and the people: what the gate asks about them.
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};

use strata_core::graph::seed::vary_encounter;
use strata_core::graph::{self, graph, Anchor, Effect, Node, Term, ThreadStatus};
use strata_core::pilot::{Pilot, Profile};
use strata_core::state::Decision;
use strata_core::{dialogue, doorstep, folk, Chime, Game, GameState, Mode, World};

use crate::corpus::{Corpus, ACT, DEAL, DECISIONS, GRAPH, MAP, MAPS, SIGHT};
use crate::{roads, seen};

macro_rules! assets {
    ($dir:literal, $kind:literal, $($name:literal)*) => {
        [$((concat!($name, $kind), include_str!(concat!("../../../crates/strata-core/assets/", $dir, "/", $name, $kind)))),*]
    };
}

/// In the order of `graph::FILES`. What they come to is held to `graph::graph()` below.
const GRAPHS: [(&str, &str); 11] = assets!("graph", ".graph",
    "shallows" "grown" "stone" "deep" "sky" "rim" "creatures" "roads" "threads" "accounts" "endings"
);

const DRAWN: [(&str, &str); 12] = assets!("maps", ".map",
    "doorstep" "doorstep_pier" "shallows" "cottage" "cairn_study" "grown" "conservatory" "stone" "loom_vault"
    "deep" "sky" "quiet_rim"
);

/// One line spoiled in a dozen ways. None for the line left out.
fn spoiled(line: &str) -> Vec<Option<String>> {
    let middle = (line.len() / 2..=line.len()).find(|&i| line.is_char_boundary(i)).unwrap();
    let last = line.char_indices().last().map_or(0, |(i, _)| i);
    let digit = line.find(|c: char| c.is_ascii_digit());
    let mut out = vec![
        None,
        Some(format!("{line}\n{line}")),
        Some(line[..middle].into()),
        Some(line[..last].into()),
        Some(format!("zz {line}")),
        Some(line.replacen(' ', "", 1)),
        Some(line.replacen(' ', "\t \t", 1)),
        Some(line.to_uppercase()),
    ];
    for (from, to) in [
        ("->", "-"), (":", ";"), (",", ",,"), ("/", " "), ("[", ""), ("]", ""), ("{", ""), ("}", ""), ("&", "|"), ("|", "&"),
        (">=", "<="), ("!", ""), ("\"", ""), ("+", "-"), ("+", "+-"), ("?", ""), ("- ", "--"),
    ] {
        if line.contains(from) {
            out.push(Some(line.replacen(from, to, 1)));
        }
    }
    if let Some(i) = digit {
        for n in ["x", "", "+7", "-7", "7", "0", "2147483648", "4294967296", "99999999999999999999"] {
            out.push(Some(format!("{}{n}{}", &line[..i], &line[i + 1..])));
        }
    }
    out
}

/// `text` with this one of its lines put another way.
fn with_line(lines: &[&str], at: usize, new: &Option<String>) -> String {
    let mut all: Vec<&str> = lines.to_vec();
    match new {
        Some(l) => all[at] = l,
        None => drop(all.remove(at)),
    }
    all.join("\n")
}

fn ask_graph(c: &mut Corpus, label: &str, files: &[(&str, &str)]) {
    match catch_unwind(|| seen::read_graph(files)) {
        Ok(said) => {
            let input: String = files.iter().map(|(name, raw)| format!("{name}\u{1}{raw}\u{1}")).collect();
            c.case(label, GRAPH, 0, input.as_bytes(), &[said]);
        }
        Err(_) => c.fell += 1,
    }
}

/// The blocks of a file, each from its `@` line to the next.
fn blocks(raw: &str) -> Vec<Vec<&str>> {
    let mut out: Vec<Vec<&str>> = Vec::new();
    for l in raw.lines() {
        if l.starts_with('@') {
            out.push(Vec::new());
        }
        if let Some(b) = out.last_mut() {
            b.push(l);
        }
    }
    out
}

pub fn graphs(c: &mut Corpus) {
    c.case("the graph played on", DECISIONS, 0, b"", &[Ok(seen::decisions().into_bytes())]);
    let whole = seen::read_graph(&GRAPHS).unwrap();
    assert!(seen::decisions().as_bytes().starts_with(&whole), "the files are not the graph's");
    ask_graph(c, "graph files", &GRAPHS);
    for i in 0..GRAPHS.len() {
        ask_graph(c, "graph files", &GRAPHS[i..=i]);
        ask_graph(c, "graph files", &GRAPHS[i..]);
        ask_graph(c, "graph files", &[&GRAPHS[..], &GRAPHS[i..=i]].concat());
    }
    let all: Vec<(&str, Vec<&str>)> = GRAPHS.iter().flat_map(|(file, raw)| blocks(raw).into_iter().map(move |b| (*file, b))).collect();
    let named = |id: &str| all.iter().find(|(_, b)| b[0].split_whitespace().nth(1) == Some(id)).map(|(_, b)| b.join("\n"));
    for (n, (file, block)) in all.iter().enumerate() {
        // A thread needs the hubs it speaks of, and a gathering its threads.
        let mut need = String::new();
        if block[0].starts_with("@thread") {
            let hubs: BTreeSet<&str> = block[1..].iter().flat_map(|l| l.split_whitespace()).filter_map(|w| {
                Some(w.split_once('/').map_or(w, |(hub, _)| hub)).filter(|id| graph().hub(id).is_some())
            }).collect();
            hubs.iter().for_each(|id| need += &format!("{}\n", named(id).unwrap()));
        }
        let gathers = block[0].starts_with("@gather");
        let whole = &GRAPHS[..10];
        for at in 0..block.len() {
            for (i, new) in spoiled(block[at]).iter().enumerate() {
                // A third of what is said, since one hub is much like the next, and all of a thread.
                if need.is_empty() && !gathers && (n + at + i) % 3 != 0 || gathers && i % 6 != 0 {
                    continue;
                }
                let raw = with_line(block, at, new);
                if gathers {
                    let others = [whole, &[(*file, raw.as_str())]].concat();
                    let others: Vec<_> = others.into_iter().filter(|(f, _)| *f != "endings.graph").collect();
                    ask_graph(c, "a graph spoiled", &others);
                } else {
                    ask_graph(c, "a graph spoiled", &[("hubs.graph", &need), (file, &raw)]);
                }
            }
        }
    }
}

fn ask_map(c: &mut Corpus, label: &str, raw: &str) {
    match catch_unwind(|| seen::read_map(raw)) {
        Ok(said) => c.case(label, MAP, 0, raw.as_bytes(), &[said]),
        Err(_) => c.fell += 1,
    }
}

pub fn maps(c: &mut Corpus) {
    c.case("the maps played on", MAPS, 0, b"", &[Ok(seen::maps().into_bytes())]);
    for (_, raw) in DRAWN {
        ask_map(c, "map files", raw);
        ask_map(c, "map files", &raw.replace("\n---\n", "\n--\n"));
        // Drained and felled, a map shows how far a mark could go if nothing were in the way.
        ask_map(c, "map files", &raw.replace('~', "."));
        ask_map(c, "map files", &raw.replace(['~', 'T'], ","));
        let lines: Vec<&str> = raw.lines().collect();
        for at in 0..lines.len() {
            spoiled(lines[at]).iter().for_each(|new| ask_map(c, "a map spoiled", &with_line(&lines, at, new)));
        }
    }
}

pub fn deals(c: &mut Corpus) {
    for seed in (0..10_000).chain([u32::MAX as u64, 1 << 53, u64::MAX]) {
        c.case("deals", DEAL, seed, b"", &[Ok(seen::deal(seed).into_bytes())]);
    }
}

// ---------- States ----------

/// One state, looked at from every side, and then a few things done to it. `n` picks which.
pub fn about(c: &mut Corpus, label: &str, s: &GameState, n: usize) {
    look(c, label, s);
    acts(c, s, n);
}

fn look(c: &mut Corpus, label: &str, s: &GameState) {
    let save = serde_json::to_string(s).unwrap();
    c.case(label, SIGHT, 0, save.as_bytes(), &[Ok(seen::sight(s).into_bytes())]);
}

pub fn act(c: &mut Corpus, s: &GameState, words: &str, does: impl FnOnce(&mut GameState) -> String) {
    let mut input = format!("{words}\0").into_bytes();
    input.extend(serde_json::to_string(s).unwrap().as_bytes());
    let mut after = s.clone();
    let said = catch_unwind(AssertUnwindSafe(|| {
        let said = does(&mut after);
        format!("{said}\n{}", serde_json::to_string(&after).unwrap())
    }));
    match said {
        Ok(said) => c.case(words.split('|').next().unwrap(), ACT, 0, &input, &[Ok(said.into_bytes())]),
        Err(_) => c.fell += 1,
    }
}

/// Where the traveller would be, stood on another map.
fn moved(s: &GameState, map: &str) -> GameState {
    let mut s = s.clone();
    let m = World::shared().map(map);
    (s.player.map_id, s.player.x, s.player.y) = (map.into(), m.spawn_x, m.spawn_y);
    s
}

fn acts(c: &mut Corpus, s: &GameState, n: usize) {
    let world = World::shared();
    let ids: Vec<&String> = world.maps.keys().collect();
    let map = ids[n % ids.len()];
    let there = moved(s, map);

    // An hour that turns, one that does not, and the end of the counter.
    let hours = [Some((n as u32 * 7 % 24 + 1) * folk::HOUR - 1), s.run.clock, Some(u32::MAX), Some(u32::MAX - 1)];
    let mut late = there.clone();
    late.run.clock = hours[if n % 5 < 3 { 0 } else { n % 4 }];
    act(c, &late, "tick", |s| folk::tick(s).to_string());

    let mut home = moved(s, if n % 3 == 0 { map } else { "shallows" });
    home.run.planks = (n % 6) as u8;
    let from = ids[(n / 5) % ids.len()];
    act(c, &home, &format!("crossed|{from}"), |s| {
        folk::crossed(s, from);
        String::new()
    });

    let who = &seen::posted()[n % seen::posted().len()];
    act(c, if n % 2 == 0 { s } else { &there }, &format!("heard|{who}"), |s| {
        folk::heard(s, who);
        String::new()
    });

    let mut said: Vec<String> = said_back(s);
    let keep = said.len().min(4);
    let turn = if said.is_empty() { 0 } else { n % said.len() };
    said.rotate_left(turn);
    said.truncate(keep);
    let odd = [
        "wed:spoon", "wed:stone", "wed:neither", "buy:biscuit", "buy:nothing", "tell:nobody:0", "tell:hydra:99", "tell:hydra:0",
        "tell:rota:+1", "tell:stilla:ask-nothing", "tell:filix", "nothing", "make:hydra:nothing", "make:hydra", "tell:cometes:more",
    ];
    said.push(odd[n % odd.len()].into());
    said.iter().for_each(|id| say(c, s, id));
    if n % 7 == 0 {
        for what in ["wedding_cake", "nothing"] {
            act(c, s, &format!("finish|{what}"), |s| seen::cue(folk::finish(s, what).and_then(|e| e.sound)));
        }
    }
    for k in 0..3 {
        let mut met = s.clone();
        met.run.meetings = (n * 3 + k) as u32;
        if k == 0 {
            met.run.strays.insert(map.clone(), vec![3, 9, 27, 61][..n % 4 + 1].to_vec());
        }
        act(c, &met, &format!("meet|{map}|{}", n % 64), |s| vary_encounter(s, world, map, (n % 64) as u8).to_string());
    }

    let nodes: Vec<(&str, &Node)> = graph().hubs.iter().flat_map(|h| h.nodes.iter().map(move |x| (h.id.as_str(), x))).collect();
    for k in 0..3 {
        let (hub, node) = nodes[(n * 3 + k) % nodes.len()];
        act(c, s, &format!("stand|{hub}|{}", node.id), |s| {
            graph::open_node(s, graph().hub(hub).unwrap(), &node.id);
            String::new()
        });
    }
    on_the_road(c, s, &there, n);
    pay(c, s, &there, n);
}

fn on_the_road(c: &mut Corpus, s: &GameState, there: &GameState, n: usize) {
    let world = World::shared();
    for s in [s, there] {
        let map = world.map(&s.player.map_id);
        if s.party.is_empty() {
            continue;
        }
        let i = n % map.portals.len();
        act(c, s, &format!("blocked|{}|{i}", map.id), |s| {
            roads::blocked(s, &map.portals[i]);
            String::new()
        });
        act(c, s, &format!("arrive|{}|{i}", map.id), |s| {
            roads::arrive(s, world, &map.portals[i]);
            String::new()
        });
    }
    let to = ["grown", "stone", "deep", "sky", "quiet_rim", "doorstep_pier", "nowhere"][n % 7];
    for (kind, from) in [("first", if to == "quiet_rim" { "sky" } else { "shallows" }), ("trace", "cottage"), ("trace", "shallows"), ("last", "cottage")] {
        let id = format!("{kind}:{to}");
        act(c, &moved(s, from), &format!("road|{id}"), |s| seen::cue(roads::answer(s, world, &id)));
    }
    if n % 4 == 0 {
        let mut forgotten = there.clone();
        forgotten.run.walked.clear();
        act(c, &forgotten, "recall", |s| {
            roads::recall(s);
            String::new()
        });
        act(c, there, "land", |s| {
            doorstep::land(s);
            String::new()
        });
    }
}

/// What a decision pays, and what a companion makes of it. Rust pays only as part of an answer,
/// so what the answer's own effects would change is left out, or the answer is.
fn pay(c: &mut Corpus, s: &GameState, there: &GameState, n: usize) {
    let mut all = Vec::new();
    for f in graph::threads(s).iter().filter(|f| f.status == ThreadStatus::Loose) {
        all.extend(f.thread.tie.iter().cloned());
        all.extend(f.thread.parts.iter().map(|p| p.answer.clone()));
    }
    let parts: Vec<_> = graph().threads.iter().flat_map(|t| t.parts.iter().map(|p| p.answer.clone())).collect();
    all.push(parts[n % parts.len()].clone());
    let ties: Vec<_> = graph().threads.iter().flat_map(|t| t.tie.iter().chain(&t.open).cloned()).collect();
    all.push(ties[n % ties.len()].clone());
    for (k, a) in all.iter().enumerate().filter(|(k, _)| k % 5 == n % 5 || k + 2 >= all.len()) {
        let choice = &graph().hub(&a.hub).unwrap().node(&a.node).unwrap().choices[a.choice];
        if choice.effects.iter().any(|e| matches!(e, Effect::Win(_) | Effect::Fight(_) | Effect::Standing(..) | Effect::Unpick)) {
            continue;
        }
        let mut before = if k % 2 == 0 { s.clone() } else { there.clone() };
        if k % 3 == 0 {
            before.lesson_due = false;
        }
        let words = format!("pay|{}|{}|{}", a.hub, a.node, a.choice);
        let mut input = format!("{words}\0").into_bytes();
        input.extend(serde_json::to_string(&before).unwrap().as_bytes());
        before.run.active = Some((a.hub.clone(), a.node.clone()));
        let paid = catch_unwind(AssertUnwindSafe(|| {
            graph::choose(&mut before, a.choice, "shallows", None);
            let mut told = GameState::new(0);
            told.lesson_due = before.lesson_due;
            told.run.seeking_hours = before.run.seeking_hours;
            told.run.rewarded = before.run.rewarded.clone();
            told.run.familiar = before.run.familiar.clone();
            told.run.standing = before.run.standing.clone();
            told.run.heard = before.run.heard.clone();
            serde_json::to_string(&told).unwrap()
        }));
        match paid {
            Ok(told) => c.case("pay", ACT, 0, &input, &[Ok(told.into_bytes())]),
            Err(_) => c.fell += 1,
        }
    }
}

/// Six travellers somewhere along a journey: some early, some late, one at the end.
pub fn travellers() -> Vec<GameState> {
    Profile::ALL.into_iter().enumerate().map(|(i, profile)| {
        let seed = [42, 7, 1234][i % 3];
        let mut pilot = Pilot::new(seed, profile);
        pilot.run().unwrap();
        let mut g = Game::new(seed);
        let stop = pilot.trace.len() * [35, 60, 85, 100, 50, 75][i % 6] / 100;
        pilot.trace.into_iter().take(stop).for_each(|cmd| drop(g.step(cmd)));
        g.state
    }).collect()
}

/// The six of them stood on every map at every hour of eight days. Half of them at a time.
pub fn days(c: &mut Corpus, half: usize) {
    let bases = travellers();
    let mut n = 0;
    for base in &bases {
        for m in World::shared().maps.values() {
            let spots = folk::spots(&m.id);
            for hour in 0..24u32 {
                let mut s = moved(base, &m.id);
                (s.mode, s.dialogue, s.battle, s.run.active) = (Mode::Overworld, None, None, None);
                s.run.clock = (n % 23 != 22).then_some(hour * folk::HOUR + n as u32 * 37 % folk::HOUR);
                s.run.planks = (n % 6) as u8;
                s.run.spoke = if n % 2 == 0 { Vec::new() } else { seen::posted().iter().filter(|id| id.len() % 5 != n % 5).cloned().collect() };
                s.run.standing = BTreeMap::from([(["shallows", "grown", "stone", "deep", "sky"][n % 5].to_string(), n as i32 % 4 - 1)]);
                if n % 3 == 0 && !spots.is_empty() {
                    (s.player.x, s.player.y) = spots[n / 3 % spots.len()];
                }
                if n % 4 == 1 {
                    s.player.pebbles = n as u32 % 8;
                }
                if n % 11 == 0 {
                    ["wedding_seen", "wedding_spoon", "elixir_returned", "door_met", "door_note", "door_journal"].iter().take(n % 7).for_each(|f| s.set_flag(f));
                }
                if n % 2 == half {
                    about(c, "seen at every hour", &s, n);
                }
                n += 1;
            }
        }
    }
}

/// Everything there is to answer the folk with, as they are talking now.
fn said_back(s: &GameState) -> Vec<String> {
    seen::choices(s).into_iter().filter(|id| id.contains(':')).collect()
}

fn say(c: &mut Corpus, s: &GameState, id: &str) {
    if id.starts_with("make:") {
        // Asking is behind `resolve_choice`, which goes on to other things if there is no such
        // question. With nobody talking beforehand, somebody talking after is the asking.
        let mut quiet = s.clone();
        dialogue::close_dialogue(&mut quiet);
        act(c, &quiet, &format!("ask|{id}"), |s| {
            let before = s.clone();
            dialogue::resolve_choice(s, id);
            let asked = s.run.active.is_some();
            if !asked {
                *s = before;
            }
            asked.to_string()
        });
    } else {
        act(c, s, &format!("answer|{id}"), |s| match folk::answer(s, id) {
            Some((d, cue)) => {
                dialogue::open_dialogue(s, d);
                seen::cue(Some(cue))
            }
            None => "-".into(),
        });
    }
}

/// What few journeys come to: every hour as it turns, every deed as it is told, everything a
/// friend is told, and everyone who has an account or an opinion being asked for it.
pub fn rare(c: &mut Corpus) {
    let world = World::shared();
    let plain = |seed: u64, map: &str, hour: u32| {
        let mut s = moved(&Game::ashore(seed).state, map);
        s.toast = None;
        s.run.clock = Some(hour * folk::HOUR);
        s
    };
    for map in world.maps.keys() {
        for hour in 1..24 {
            let mut s = plain(42, map, hour);
            s.run.clock = Some(hour * folk::HOUR - 1);
            act(c, &s, "tick", |s| folk::tick(s).to_string());
        }
    }
    let won = ["chime_growth", "chime_stone", "chime_deep", "chime_sky", "ordeal_won", "excubitor_open", "none"];
    for map in world.maps.keys() {
        for flag in won {
            let mut s = plain(42, map, 1);
            s.set_flag(flag);
            act(c, &s, "recall", |s| {
                roads::recall(s);
                String::new()
            });
        }
    }
    // In everybody's way, wherever they would be, and where the two the maps know stand by day.
    let mut spots: BTreeSet<(i32, i32)> = world.maps.keys().flat_map(|m| folk::spots(m)).collect();
    spots.extend(world.maps.values().flat_map(|m| m.npcs.iter().map(|n| (n.x, n.y))));
    for (k, map) in world.maps.keys().enumerate() {
        for (i, (x, y)) in spots.iter().enumerate() {
            let mut s = plain(42, map, (k + i) as u32 % 24);
            (s.player.x, s.player.y) = (*x, *y);
            look(c, "in somebody's way", &s);
        }
    }
    for (i, (flag, foe)) in crate::prose::done().iter().enumerate() {
        for (k, map) in ["shallows", "grown", "stone", "deep", "sky"].into_iter().enumerate() {
            for beaten in [false, true] {
                let mut s = plain((i * 5 + k) as u64, map, 5 + k as u32);
                s.set_flag(flag);
                if let (Some(id), true) = (foe, beaten) {
                    s.mark_defeated(*id);
                }
                about(c, "a deed and its telling", &s, i * 10 + k);
            }
        }
    }
    let spoken = |mut s: GameState| {
        s.run.spoke = seen::posted().to_vec();
        s
    };
    for (k, map) in world.maps.keys().enumerate() {
        for known in [1, 0] {
            let mut s = spoken(plain(k as u64, map, 4 + k as u32));
            for country in ["shallows", "grown", "stone", "deep", "sky"] {
                s.run.standing.insert(country.into(), known);
            }
            seen::posted().iter().for_each(|id| say(c, &s, &format!("tell:{id}:more")));
            about(c, "among friends", &s, k);
        }
    }
    let mut n = 0;
    let mut asking = |c: &mut Corpus, s: GameState| {
        for m in ["shallows", "stone", "cottage"].into_iter().chain(world.maps.keys().map(String::as_str)).step_by(3) {
            for hour in [2, 4, 5, 12] {
                let mut s = moved(&s, m);
                s.run.clock = Some(hour * folk::HOUR);
                about(c, "an account or an opinion", &s, n);
                let s = spoken(s);
                about(c, "an account or an opinion", &s, n);
                said_back(&s).iter().for_each(|id| say(c, &s, id));
                n += 1;
            }
        }
    };
    for t in graph().threads.iter().filter(|t| t.accounts.is_some()) {
        for notes in [0, 4] {
            let loose = (0..100).find_map(|seed| {
                let mut s = plain(seed, "shallows", 4);
                let a = &t.open[0];
                s.run.decisions.push(Decision { hub: a.hub.clone(), node: a.node.clone(), choice: a.choice, unpicked: false });
                s.player.chimes.extend([Chime::Growth, Chime::Stone, Chime::Deep, Chime::Sky].into_iter().take(notes));
                t.read(&s).is_some_and(|f| f.status == ThreadStatus::Loose).then_some(s)
            });
            asking(c, loose.unwrap());
        }
    }
    // Whatever the graph has set, everyone with an opinion has it.
    let mut s = plain(42, "shallows", 4);
    for l in graph().hubs.iter().filter(|h| matches!(h.anchor, Anchor::Talk { .. })).flat_map(|h| h.when.literals()) {
        if let Term::Flag(f) = &l.term {
            s.set_flag(&graph::flag_key(f));
        }
    }
    asking(c, s);
}
