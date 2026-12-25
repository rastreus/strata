//! Phase 9, *The shape settles*: the threads gather only on the stair, each
//! ending takes up what was tied and leaves out the rest kindly, and two small
//! scenes come round again because their causes still hold.

use std::collections::BTreeSet;

use strata_core::graph::{self, graph, Hub, Target, ThreadStatus};
use strata_core::state::{Dir, StoryBeat};
use strata_core::{Command, Game, Mode};

const PHASE1: &str = include_str!("fixtures/phase1.json");

fn start(s: &mut strata_core::GameState, id: &str) {
    let h = graph().hub(id).unwrap();
    assert!(graph::is_open(s, h), "{id} is not open");
    graph::open_node(s, h, "start");
}

fn answer(s: &mut strata_core::GameState, i: usize) {
    let (_, node) = graph::active_node(s).unwrap();
    assert!(graph::holds(s, &node.choices[i].cond));
    graph::choose(s, i, "shallows", None);
}

/// A journey with one thread tied: the phase-1 save, whose letter is still
/// loose, with the desk answer that ties it.
fn with_tied_letter() -> Game {
    let mut g = Game::from_save_json(PHASE1).unwrap();
    start(&mut g.state, "writing_desk");
    answer(&mut g.state, 0);
    assert_eq!(
        graph().threads.iter().find(|t| t.id == "letter").unwrap().read(&g.state).unwrap().status,
        ThreadStatus::Tied
    );
    g
}

// ---------- the gathering ----------

#[test]
fn the_threads_gather_only_on_the_stair() {
    let mut g = with_tied_letter();
    let before = g.view();
    assert!(before.threads.iter().all(|t| t.gather.is_none()));
    // And in the JSON the page and the state layer read, not a letter of it.
    let json = serde_json::to_string(&before).unwrap();
    assert!(!json.contains("\"gather\""));

    // The stair is where the shape settles, and not a step before it.
    g.state.advance_beat(StoryBeat::ApproachInmostCave);
    let after = g.view();
    let letter = after.threads.iter().find(|t| t.question.contains("Whoever Comes After")).unwrap();
    assert_eq!(
        letter.gather,
        Some("What is written here is written for somebody."),
        "the line arrives with the first of its threads"
    );
    assert!(serde_json::to_string(&after).unwrap().contains("\"gather\""));

    // The line reads with any of its threads missing: one member is enough,
    // and the line is the graph's own word, not a count.
    assert!(!letter.gather.unwrap().contains(char::is_numeric));
    assert!(letter.gather.unwrap().ends_with('.'));
}

/// No save before Act III shows which threads belong together, however the
/// page is asked for: the kept view recomputes when the stair opens.
#[test]
fn the_kept_page_turns_over_when_the_stair_opens() {
    let mut g = with_tied_letter();
    let kept = g.to_save_json(); // a save made before the stair
    let mut writer = strata_core::json::ViewWriter::default();
    let mut before = String::new();
    writer.write_json(&g.state, g.world, &mut before);
    assert!(!before.contains("gather"));

    g.state.advance_beat(StoryBeat::ApproachInmostCave);
    let mut after = String::new();
    writer.write_json(&g.state, g.world, &mut after);
    assert!(after.contains("gather"), "the page must refresh at the stair");
    assert_ne!(before, after);

    // And a save from before the stair opens without it, however late it is read.
    let old = Game::from_save_json(&kept).unwrap();
    let v = old.view();
    assert!(v.threads.iter().all(|t| t.gather.is_none()));
}

#[test]
fn every_gather_is_well_formed() {
    let g = graph();
    assert!(g.gathers.len() >= 4, "the shape needs more than a pair");
    let mut seen = BTreeSet::new();
    for gather in &g.gathers {
        let id = gather.id.clone();
        assert!(seen.insert(id), "duplicate gather {}", gather.id);
        assert!(gather.threads.len() >= 2, "{} gathers one thread", gather.id);
        assert!(gather.threads.len() <= 5, "{} gathers too much", gather.id);
        assert!(gather.line.ends_with('.'), "{} does not stop", gather.id);
        assert!(!gather.line.contains(char::is_numeric), "{} counts", gather.id);
        assert!(!gather.line.ends_with('?'), "{} asks instead of settling", gather.id);
        for t in &gather.threads {
            assert!(
                g.threads.iter().any(|x| &x.id == t),
                "{} names an unknown thread {t}",
                gather.id
            );
        }
        for word in ["you", "your", "should", "must", "go to", "stair", "roundel", "ochre", "small print"] {
            assert!(
                !gather.line.to_lowercase().contains(word),
                "{} says '{word}'",
                gather.id
            );
        }
    }
    for t in &g.threads {
        assert!(
            g.gathers.iter().filter(|x| x.threads.contains(&t.id)).count() <= 1,
            "{} is gathered twice",
            t.id
        );
    }
}

// ---------- the endings take up ----------

#[test]
fn each_ending_takes_up_what_was_tied_and_leaves_out_the_rest() {
    for id in ["quilt", "bell", "quiet", "loan", "chord"] {
        let e = graph().ending(id).unwrap();
        let mut g = Game::from_save_json(PHASE1).unwrap();
        g.state.run.ending = Some(id.into());
        let plain = g.view().ending.unwrap();
        assert_eq!(plain.lines, e.close, "{id} says more than itself with nothing tied");

        start(&mut g.state, "writing_desk");
        answer(&mut g.state, 0);
        let held = g.view().ending.unwrap();
        assert_eq!(held.lines.len(), e.close.len() + 1, "{id}");
        assert_eq!(held.lines.last().unwrap(), &e.takes, "{id}");
        assert!(!e.takes.contains(char::is_numeric), "{id} counts what was tied");
        assert!(!e.takes.ends_with('?'), "{id} asks instead of taking up");
        assert!(
            !e.takes.to_lowercase().contains("ochre") && !e.takes.to_lowercase().contains("small print"),
            "{id} remarks on a scene that comes round again"
        );
    }
}

// ---------- the two scenes that come round again ----------

/// The two boards that stand where the causes still hold: by the stair, and on
/// the way home. A board is found by reading the ground, says only what is
/// there, answers nothing, and costs nobody a turn who does not stop to read.
#[test]
fn the_two_scenes_stand_in_every_seed_and_answer_nothing() {
    let world = strata_core::World::shared();
    let map = world.map("quiet_rim");
    let board = |text: &str| {
        map.signs
            .iter()
            .find(|s| s.text.contains(text))
            .unwrap_or_else(|| panic!("the board about '{text}' is missing"))
    };
    let stair = board("An ochre line");
    let word = board("A word is walking the path");
    // Both stand at their causes: on the stair the line is measuring, and on
    // the way home the word is walking. Neither takes a tile of mark ground,
    // so no stone anywhere moves for them.
    assert_eq!((stair.x, stair.y), (16, 27), "the line's board is not on the stair");
    assert_eq!((word.x, word.y), (13, 3), "the word's board is not on the way home");
    for seed in 0..200u64 {
        let mut g = Game::ashore(seed);
        for sign in [stair, word] {
            // Reading one costs the player a turn and nothing else.
            g.state.player.map_id = "quiet_rim".into();
            (g.state.player.x, g.state.player.y) = (sign.x, sign.y);
            let before = g.state.turn;
            g.step(strata_core::Command::Confirm);
            assert!(g.state.dialogue.is_some(), "seed {seed}: the board says nothing");
            let d = g.view().dialogue.unwrap();
            assert!(!d.has_more, "a board says one line");
            assert!(d.choices.is_empty(), "a board answers nothing");
            g.step(strata_core::Command::Confirm);
            assert_eq!(g.state.mode, Mode::Overworld);
            assert!(g.state.run.decisions.is_empty(), "a board takes no decision");
            assert_eq!(g.state.turn, before + 2, "reading a board costs a turn");
            // And reading it again says the same thing, because the cause holds.
            g.step(strata_core::Command::Confirm);
            assert_eq!(g.view().dialogue.unwrap().text, d.text);
            g.step(strata_core::Command::Confirm);
        }
    }
}

/// Stand on a tile of the Rim and read what is there.
fn read_at(g: &mut Game, x: i32, y: i32) -> String {
    g.state.player.map_id = "quiet_rim".into();
    (g.state.player.x, g.state.player.y) = (x, y);
    g.step(Command::Confirm);
    let read = g.view().dialogue.unwrap_or_else(|| panic!("nothing to read at {x},{y}")).text;
    g.step(Command::Confirm);
    read
}

/// Both boards stand in gateways, which nobody stops in. So each has something small lying on
/// the road beside it, there to be noticed, and the board is read from that.
#[test]
fn what_lies_on_the_road_shows_the_way_to_each_board() {
    let map = strata_core::World::shared().map("quiet_rim");
    assert_eq!(map.traces.len(), 2);
    for t in &map.traces {
        let board = map.signs.iter().find(|s| (s.x, s.y) == t.board).unwrap();
        // Its name is what it looks like, and gives away none of what is written there.
        for word in t.name.to_lowercase().split(' ').filter(|w| w.len() > 5) {
            assert!(!board.text.to_lowercase().contains(word), "{} says '{word}'", t.id);
        }
        for word in ["ochre", "count", "measur", "word", "walk", "footprint", "smaller print"] {
            assert!(!t.name.to_lowercase().contains(word), "{} says '{word}'", t.id);
        }
        let mut g = Game::ashore(42);
        assert_eq!(read_at(&mut g, t.x, t.y), board.text, "standing on it");
        assert_eq!(read_at(&mut g, t.board.0, t.board.1), board.text, "at the board as before");
        // It takes no ground from the marks, so no stone moved for it, in any seed.
        for seed in 0..2000u64 {
            let g = Game::ashore(seed);
            assert!(
                g.state.run.marks.iter().all(|m| m.map != "quiet_rim" || (m.x, m.y) != (t.x, t.y)),
                "seed {seed}: a mark stands on {}",
                t.id
            );
        }
    }

    // On foot from where the road comes in: a step up it, a turn aside, and it is read.
    let mut g = Game::ashore(42);
    g.state.player.map_id = "quiet_rim".into();
    (g.state.player.x, g.state.player.y) = (16, 26);
    g.state.player.facing = Dir::Up;
    let near = |g: &Game, id: &str| g.view().map.entities.iter().any(|e| e.kind == "trace" && e.id == id && e.active && !e.beckons);
    assert!(near(&g, "ringed_stone") && near(&g, "letters"));
    g.step(Command::Move(Dir::Up));
    g.state.player.facing = Dir::Left;
    g.step(Command::Confirm);
    assert!(g.view().dialogue.unwrap().text.starts_with("An ochre line"));
}

/// Nobody remarks on them: no gathered line, no kept line, no ending line.
#[test]
fn nobody_remarks_on_the_scenes_that_come_round() {
    let said = |s: &str| {
        let low = s.to_lowercase();
        low.contains("ochre") || low.contains("small print")
    };
    for gather in &graph().gathers {
        assert!(!said(&gather.line), "{} mentions a scene", gather.id);
    }
    for t in &graph().threads {
        assert!(!said(&t.question) && !said(&t.kept), "{} mentions a scene", t.id);
    }
    for e in &graph().endings {
        assert!(!said(&e.hum) && !said(&e.takes) && !said(&e.echo), "{} mentions a scene", e.id);
        for l in e.homecoming.iter().chain(&e.close) {
            assert!(!said(l), "{} mentions a scene", e.id);
        }
    }
}

/// Every way through a scene: the answers given, and all that was read on the way.
fn ways(h: &Hub) -> Vec<(Vec<usize>, String)> {
    fn on(h: &Hub, id: &str, taken: Vec<usize>, read: String, out: &mut Vec<(Vec<usize>, String)>) {
        let n = h.node(id).unwrap();
        let read = n.lines.iter().chain(n.asides.iter().map(|(_, l)| l)).fold(read, |r, l| r + "\n" + l);
        for (i, c) in n.choices.iter().enumerate() {
            let (mut taken, read) = (taken.clone(), read.clone() + "\n" + &c.label);
            taken.push(i);
            match &c.target {
                Target::Node(to) => on(h, to, taken, read, out),
                _ => out.push((taken, read)),
            }
        }
    }
    let mut out = Vec::new();
    on(h, "start", Vec::new(), String::new(), &mut out);
    out
}

/// Words that would put an end to a thing that walks or a thing that measures.
const ENDS: [&str; 16] = [
    "dries", "dried", "dry now", "back in the ledger", "back on the page", "back where it", "stops",
    "stopped", "stood still", "goes still", "comes to rest", "gives up", "finish", "is done", "last lap", "asleep",
];

fn ended_by(read: &str) -> Option<&'static str> {
    let low = read.to_lowercase();
    ENDS.into_iter().find(|w| low.contains(w))
}

/// The scene shows its cause on every way through it, and nothing read from there on ends it.
fn cause_holds(h: &Hub, cause: &str) -> Result<(), String> {
    for (taken, read) in ways(h) {
        let Some(at) = read.find(cause) else {
            return Err(format!("{} {taken:?} never shows '{cause}'", h.id));
        };
        if let Some(word) = ended_by(&read[at..]) {
            return Err(format!("{} {taken:?} ends the cause: '{word}'", h.id));
        }
    }
    Ok(())
}

/// Where each cause is shown. The word walked off the page and is out with a smaller print
/// beside it; the lobe went out to measure and begins its count again.
const CAUSES: [(&str, &str); 4] = [
    ("lost_line", "A name walked off the page"),
    ("stray_name", "leaves a smaller print beside it"),
    ("find_seventh", "It keeps going round"),
    ("seventh", "begins counting again"),
];

/// The cause of each still holds: whatever the player answered at the first scene, the word is
/// still out walking and the line still measuring, and the boards on the Rim say so.
#[test]
fn the_causes_still_hold_after_every_answer() {
    for (id, cause) in CAUSES {
        cause_holds(graph().hub(id).unwrap(), cause).unwrap();
    }
    // Played, every way through both scenes in one journey, and then read from the Rim.
    let hub = |id: &str| graph().hub(id).unwrap();
    let mut played = 0;
    for (word, _) in ways(hub("stray_name")) {
        for (line, _) in ways(hub("seventh")) {
            let mut g = Game::ashore(42);
            for (id, taken) in [("stray_name", &word), ("seventh", &line)] {
                start(&mut g.state, id);
                for i in taken {
                    answer(&mut g.state, *i);
                }
                assert!(g.state.run.closed.contains(id), "{id} {taken:?} is not over");
            }
            for ((x, y), going) in [
                ((16, 27), "starting its count again"),
                ((13, 3), "A word is walking the path here"),
            ] {
                let read = read_at(&mut g, x, y);
                assert!(read.contains(going), "after {word:?} and {line:?} the board says: {read}");
            }
            played += 1;
        }
    }
    assert_eq!(played, 16);
}

/// Nor does anything said anywhere else in the game put an end to either.
#[test]
fn nothing_said_elsewhere_ends_a_cause() {
    let mut said: Vec<(String, &str)> = Vec::new();
    for h in &graph().hubs {
        for n in &h.nodes {
            let at = format!("{}/{}", h.id, n.id);
            said.extend(n.lines.iter().map(|l| (at.clone(), l.as_str())));
            said.extend(n.asides.iter().map(|(_, l)| (at.clone(), l.as_str())));
            said.extend(n.choices.iter().map(|c| (at.clone(), c.label.as_str())));
        }
    }
    for t in &graph().threads {
        for l in [&t.local, &t.away, &t.question, &t.kept, &t.say, &t.reply] {
            said.push((format!("thread {}", t.id), l));
        }
    }
    for e in &graph().endings {
        for l in e.homecoming.iter().chain(&e.close).chain([&e.hum, &e.takes, &e.echo]) {
            said.push((format!("ending {}", e.id), l));
        }
    }
    let about = |l: &str| {
        let low = l.to_lowercase();
        ["ochre line", "ochre strand", "oldest lobe", "wet word", "wet tracks", "walked off the page", "raft", "smaller print", "still wet"]
            .iter()
            .any(|w| low.contains(w))
    };
    let mut found = 0;
    for (at, l) in &said {
        if about(l) {
            found += 1;
            assert_eq!(ended_by(l), None, "{at}: {l}");
        }
    }
    assert!(found >= 8, "only {found} lines speak of either, so this reads the wrong words");
}

/// Answers that would end a cause are caught, the first of them one the game used to offer.
#[test]
fn an_answer_that_ends_a_cause_is_caught() {
    let changed = |id: &str, change: &dyn Fn(&mut Hub)| {
        let mut h = graph().hub(id).unwrap().clone();
        change(&mut h);
        let cause = CAUSES.iter().find(|c| c.0 == id).unwrap().1;
        cause_holds(&h, cause)
    };
    let label = |node: usize, choice: usize, to: &'static str| {
        move |h: &mut Hub| h.nodes[node].choices[choice].label = to.into()
    };
    assert!(changed("stray_name", &label(1, 1, "Keep watch till the ink dries")).is_err());
    assert!(changed("lost_line", &label(1, 0, "Put it back in the ledger")).is_err());
    assert!(changed("seventh", &|h| h.nodes[1].lines[0] = "The small voice stops. A tiny knot slips aboard.".into()).is_err());
    assert!(changed("seventh", &|h| h.nodes[0].lines[0] = "An ochre line goes round a tree.".into()).is_err());
    assert!(changed("seventh", &|_| ()).is_ok());
}

/// The Journal's questions are all accounted for, over every whole run the
/// battery plays: each one opened is on the page still, loose, tied or gone
/// by, with its finding kept — and none of them is ever summed for the player.
#[test]
fn the_journals_questions_are_all_accounted_for() {
    use strata_core::pilot::{Pilot, Profile};
    let mut runs = 0;
    for seed in [42, 7, 1234] {
        for heed in [false, true] {
            for profile in Profile::ALL {
                let mut p = Pilot::new(seed, profile);
                p.heeds = heed;
                let r = p.run().unwrap_or_else(|e| panic!("{e}"));
                runs += 1;
                let s = &p.game.state;
                let page = graph::threads(s);
                let opened: Vec<_> = graph()
                    .threads
                    .iter()
                    .filter(|t| t.read(s).is_some())
                    .collect();
                assert_eq!(page.len(), opened.len(), "{} seed {seed} heed {heed}", r.profile);
                for found in &page {
                    assert!(
                        matches!(
                            found.status,
                            ThreadStatus::Loose | ThreadStatus::Tied | ThreadStatus::GoneBy
                        ),
                        "{} seed {seed}: {} is unaccounted",
                        found.thread.id,
                        r.profile
                    );
                    if found.status == ThreadStatus::Tied {
                        assert!(
                            !found.thread.kept.is_empty(),
                            "{} keeps nothing",
                            found.thread.id
                        );
                    }
                    assert!(
                        !found.thread.question.contains(char::is_numeric),
                        "{} is summed",
                        found.thread.id
                    );
                }
            }
        }
    }
    assert_eq!(runs, 36);
}
