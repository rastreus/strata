//! Phase 9, *The shape settles*: the threads gather only on the stair, each
//! ending takes up what was tied and leaves out the rest kindly, and two small
//! scenes come round again because their causes still hold.

use std::collections::BTreeSet;

use strata_core::graph::{self, graph, ThreadStatus};
use strata_core::state::StoryBeat;
use strata_core::{Game, Mode};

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
    let mut writer = strata_core::view::ViewWriter::default();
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

/// The cause of each still holds: whatever the player answered at the first
/// scene, the ledger line stays empty and the lobe keeps measuring.
#[test]
fn the_causes_still_hold_after_every_answer() {
    // The word's cause: the name is out of the ledger, and nothing puts it back.
    let mentor = graph().hub("lost_line").unwrap();
    let stray = graph().hub("stray_name").unwrap();
    for h in [mentor, stray] {
        for n in &h.nodes {
            for c in &n.choices {
                assert!(
                    !c.effects.iter().any(|e| matches!(e, graph::Effect::Flag(_))),
                    "{}: {} would end the cause",
                    h.id,
                    c.label
                );
            }
        }
    }
    // The line's cause: no answer in the wood keeps the lobe from measuring.
    let seventh = graph().hub("seventh").unwrap();
    for n in &seventh.nodes {
        for c in &n.choices {
            assert!(
                !c.effects.iter().any(|e| matches!(e, graph::Effect::Shut(_))),
                "seventh: {} shuts something",
                c.label
            );
        }
    }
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
