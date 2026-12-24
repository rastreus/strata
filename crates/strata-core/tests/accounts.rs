//! Laws for Phase 7: two factual accounts survive side by side until looked at,
//! meanings are never settled by the game, companion parts require a raised
//! companion of that nature, and learnable conditions never depend on the seed.

use std::collections::BTreeSet;

use strata_core::dialogue::{resolve_choice, start_npc_dialogue};
use strata_core::folk::{self, HOUR};
use strata_core::graph::{self, graph, Anchor, Effect, Target, Thread, ThreadStatus};
use strata_core::raising;
use strata_core::state::{Companion, Heard};
use strata_core::view::ViewWriter;
use strata_core::{Chime, Distinctive, Game, GameState, ALL_SPECIES};

fn mark_map(hub: &str) -> &'static str {
    match &graph().hub(hub).unwrap().anchor {
        Anchor::Mark { map } => map.as_str(),
        _ => panic!("{hub} is not a mark"),
    }
}

fn finish_active(s: &mut GameState) {
    while let Some((_, node)) = graph::active_node(s) {
        let avail = graph::available(s, node);
        let i = avail
            .iter()
            .find(|(_, c)| c.target != Target::Leave)
            .unwrap_or(&avail[0])
            .0;
        graph::choose(s, i, "", None);
    }
}

fn open_try(s: &mut GameState, t: &'static Thread) {
    let a = &t.open[0];
    let map = mark_map(&a.hub);
    s.player.map_id = map.into();
    // Ensure the opening practical try is available without triggering the true tie condition.
    set_condition_for_thread(s, &t.id, false);
    let hub = graph().hub(&a.hub).unwrap();
    graph::open_node(s, hub, "start");
    graph::choose(s, a.choice, "", None);
    finish_active(s);
}

fn tie_by_looking(s: &mut GameState, t: &'static Thread) {
    let a = &t.tie[0];
    let map = mark_map(&a.hub);
    s.player.map_id = map.into();
    set_condition_for_thread(s, &t.id, true);
    let hub = graph().hub(&a.hub).unwrap();
    graph::open_node(s, hub, "start");
    let (_, node) = graph::active_node(s).unwrap();
    let step = node
        .choices
        .iter()
        .position(|c| c.target == Target::Node(a.node.clone()))
        .unwrap();
    graph::choose(s, step, "", None);
    graph::choose(s, a.choice, "", None);
    finish_active(s);
}

fn set_condition_for_thread(s: &mut GameState, id: &str, true_view: bool) {
    match id {
        // full_bucket: evening reveals the crab; morning/noon allows practical tries.
        "bucket" => s.run.clock = Some(if true_view { 2 * HOUR } else { 0 }),
        // loose_gate: no vigilia lead/road reveals movement; vigilia lead/road holds it still.
        "gate" => {
            s.run.clock = Some(0);
            if true_view {
                let sp = ALL_SPECIES.iter().find(|sp| sp.distinctive != Distinctive::Vigilia).unwrap();
                s.party = vec![Companion::new(sp.id, 1, 0, "grown")];
            } else {
                let sp = ALL_SPECIES.iter().find(|sp| sp.distinctive == Distinctive::Vigilia).unwrap();
                let mut c = Companion::new(sp.id, 1, 0, "grown");
                c.roads.insert(Distinctive::Vigilia);
                s.party = vec![c];
            }
        }
        // milestone: market day (day 2 morning) reveals the scrape; day 1 allows tries.
        "milestone" => s.run.clock = Some(if true_view { 3 * HOUR } else { 0 }),
        // tucked_rock: noon reveals the shrimp; morning allows tries.
        "rock" => s.run.clock = Some(if true_view { HOUR } else { 0 }),
        // lone_ladder: morning reveals the spider; noon allows tries.
        "ladder" => s.run.clock = Some(if true_view { 0 } else { HOUR }),
        // rain_glasses: chimes>=1 makes a glass sing; 0 chimes is quiet.
        "glasses" => {
            s.run.clock = Some(0);
            if true_view {
                s.player.chimes.insert(Chime::Growth);
            } else {
                s.player.chimes.clear();
            }
        }
        other => panic!("unexpected account thread {other}"),
    }
}

fn hear_from(s: &mut GameState, person: &str, thread_id: &str) -> Vec<String> {
    let home = folk::home_of(person).unwrap();
    s.player.map_id = home.into();
    // Ensure it is a second stop in the same hour so the exchange menu offers `ask-*`.
    if !s.run.spoke.iter().any(|k| k == person) {
        s.run.spoke.push(person.into());
    }
    let d = folk::talk(s, person).unwrap();
    let topic = format!("tell:{person}:ask-{thread_id}");
    assert!(
        d.choices.iter().any(|c| c.next_id == topic),
        "{person} should offer {topic}, got {:?}",
        d.choices
    );
    let (reply, _) = folk::answer(s, &topic).unwrap();
    reply.lines
}

#[test]
fn six_threads_keep_both_accounts_side_by_side_until_looked_at() {
    let threads: Vec<_> = graph()
        .threads
        .iter()
        .filter(|t| t.accounts.is_some())
        .collect();
    assert!(threads.len() >= 6, "only {} account threads", threads.len());

    for t in threads {
        let a = t.accounts.as_ref().unwrap();
        let home_country = folk::home_of(&a.home).unwrap();
        let abroad_country = folk::home_of(&a.abroad).unwrap();
        assert_eq!(home_country, mark_map(&t.open[0].hub));
        assert_ne!(home_country, abroad_country, "{} home and abroad share a country", t.id);

        let local: Vec<_> = t.local.split_whitespace().collect();
        let away: Vec<_> = t.away.split_whitespace().collect();
        assert_eq!(local.len(), away.len());
        assert_eq!(local.iter().zip(&away).filter(|(x, y)| x != y).count(), 1, "{}", t.id);

        for home_first in [true, false] {
            let mut g = Game::ashore(42);
            open_try(&mut g.state, t);
            assert_eq!(t.read(&g.state).unwrap().status, ThreadStatus::Loose);

            // Revisiting under the same try condition shows the consequence and keeps it open.
            let hub = graph().hub(&t.open[0].hub).unwrap();
            assert!(graph::is_open(&g.state, hub));
            graph::open_node(&mut g.state, hub, "start");
            assert!(g.state.dialogue.as_ref().unwrap().lines.len() >= 2, "{} lacks consequence aside", t.id);
            graph::choose(&mut g.state, hub.node("start").unwrap().choices.len() - 1, "", None);

            let order = if home_first { [a.home.as_str(), a.abroad.as_str()] } else { [a.abroad.as_str(), a.home.as_str()] };
            for person in order {
                let lines = hear_from(&mut g.state, person, &t.id);
                let expected = if person == a.home { &t.local } else { &t.away };
                assert!(lines[0].contains(expected), "{}: {lines:?}", t.id);
            }
            assert_eq!(g.state.run.heard.len(), 2, "{}: {:?}", t.id, g.state.run.heard);
            let tv = g.view().threads.into_iter().find(|v| v.question == t.question).unwrap();
            assert_eq!(tv.status, "loose");
            assert_eq!(tv.accounts.len(), 2, "{}", t.id);
            assert_ne!(tv.accounts[0].who, tv.accounts[1].who);
            assert_ne!(tv.accounts[0].line, tv.accounts[1].line);

            // Late in the journey (4 chimes), the abroad speaker's facts coalesce to `late`.
            g.state.player.chimes.extend([Chime::Growth, Chime::Stone, Chime::Deep, Chime::Sky]);
            let late_lines = hear_from(&mut g.state, &a.abroad, &t.id);
            assert!(late_lines[0].contains(&a.late), "{}: {late_lines:?}", t.id);
            assert_eq!(g.state.run.heard.len(), 3, "history keeps home, away, and late");
            let tv = g.view().threads.into_iter().find(|v| v.question == t.question).unwrap();
            assert_eq!(tv.accounts.len(), 2, "late replaces away on the page without duplicating");
            assert!(tv.accounts.iter().any(|ac| ac.line == t.local));
            assert!(tv.accounts.iter().any(|ac| ac.line == a.late));

            // Also verify post-4-chime folk gossip from an abroad teller cannot record "home".
            if t.id != "glasses" {
                let before = g.state.run.heard.clone();
                g.state.player.map_id = abroad_country.into();
                g.state.run.spoke.clear();
                let mut probe = g.state.clone();
                probe.run.clock = Some(300);
                if folk::gossip(&probe, &a.abroad) == Some(&t.local) {
                    g.state.run.clock = Some(300);
                    start_npc_dialogue(&mut g.state, &a.abroad);
                    assert_eq!(g.state.run.heard, before);
                }
            }

            // Going to look settles the fact; hearsay leaves the page while staying in the save.
            tie_by_looking(&mut g.state, t);
            assert_eq!(t.read(&g.state).unwrap().status, ThreadStatus::Tied);
            let tv = g.view().threads.into_iter().find(|v| v.question == t.question).unwrap();
            assert_eq!(tv.status, "tied");
            assert_eq!(tv.kept, Some(t.kept.as_str()));
            assert!(tv.accounts.is_empty(), "hearsay leaves the page after looking");
            assert_eq!(g.state.run.heard.len(), 3, "hearsay remains in the save");
        }
    }
}

#[test]
fn a_meaning_is_never_settled_by_the_game_and_both_sides_can_be_helped() {
    let differing: Vec<_> = graph()
        .threads
        .iter()
        .filter(|t| !t.differ.is_empty())
        .collect();
    assert!(differing.len() >= 2, "expected at least two meaning disagreements");

    let account_hubs: BTreeSet<&str> = [
        "full_bucket", "loose_gate", "milestone", "tucked_rock", "lone_ladder", "rain_glasses",
        "bucket_oniscus", "bucket_cometes", "rock_polypus", "rock_lacuna",
    ]
    .into_iter()
    .collect();
    for id in &account_hubs {
        let h = graph().hub(id).unwrap();
        for n in &h.nodes {
            for c in &n.choices {
                assert!(
                    !c.effects.iter().any(|e| matches!(e, Effect::Tally(_, _))),
                    "{id}/{} carries a tally",
                    n.id
                );
            }
        }
    }

    for t in differing {
        assert_eq!(t.differ.len(), 2);
        let h0 = graph().hub(&t.differ[0]).unwrap();
        let h1 = graph().hub(&t.differ[1]).unwrap();
        let (p0, p1) = match (&h0.anchor, &h1.anchor) {
            (Anchor::Talk { person: a, .. }, Anchor::Talk { person: b, .. }) => (a.as_str(), b.as_str()),
            _ => panic!("differ must point to two @talk hubs"),
        };
        assert_ne!(p0, p1);
        let a = t.accounts.as_ref().unwrap();
        assert_eq!([p0, p1], [a.home.as_str(), a.abroad.as_str()]);

        for order in [[(p0, h0), (p1, h1)], [(p1, h1), (p0, h0)]] {
            let mut g = Game::ashore(42);
            let s = &mut g.state;
            let sp = ALL_SPECIES.iter().find(|sp| sp.distinctive == Distinctive::Gravitas).unwrap();
            s.party = vec![Companion::new(sp.id, 1, 0, "shallows")];
            assert!(!graph::is_open(s, h0) && !graph::is_open(s, h1));

            tie_by_looking(s, t);
            assert!(graph::is_open(s, h0) && graph::is_open(s, h1));
            let ending_before = graph::resolve_ending(s).id.clone();
            let tallies_before = s.run.tallies.clone();

            for (person, hub) in order {
                let mut bond_before = s.party[0].bond_xp;
                let mut level_before = s.party[0].level;
                s.player.map_id = folk::home_of(person).unwrap().into();
                if !s.run.spoke.iter().any(|k| k == person) {
                    s.run.spoke.push(person.into());
                }
                let d = folk::talk(s, person).unwrap();
                let next_id = format!("make:{person}:{}", hub.id);
                assert!(d.choices.iter().any(|c| c.next_id == next_id));
                resolve_choice(s, &next_id);
                assert_eq!(s.run.active.as_ref().map(|x| x.0.as_str()), Some(hub.id.as_str()));
                graph::choose(s, 0, "", None);
                finish_active(s);
                assert!(graph::is_open(s, h0) && graph::is_open(s, h1), "neither closes the other");

                // Now deliver the token to the mark and verify bond+10 each time.
                let mark = graph().hub(&t.open[0].hub).unwrap();
                s.player.map_id = mark_map(&mark.id).into();
                set_condition_for_thread(s, &t.id, false);
                graph::open_node(s, mark, "start");
                let give_idx = graph::available(s, mark.node("start").unwrap())
                    .into_iter()
                    .find(|(_, c)| c.effects.iter().any(|e| matches!(e, Effect::Bond(10))))
                    .expect("delivery choice with bond+10")
                    .0;
                graph::choose(s, give_idx, "", None);
                finish_active(s);
                let gained = (s.party[0].level > level_before) || (s.party[0].bond_xp == bond_before + 10);
                assert!(gained, "helping {person} did not pay bond+10");
                bond_before = s.party[0].bond_xp;
                level_before = s.party[0].level;
                let _ = (bond_before, level_before);
            }

            assert_eq!(s.run.tallies, tallies_before);
            assert_eq!(graph::resolve_ending(s).id, ending_before);

            // Late asides appear after 4 chimes (one thinks again; opinions need not converge).
            s.player.chimes.extend([Chime::Growth, Chime::Stone, Chime::Deep, Chime::Sky]);
            for (_, hub) in order {
                graph::open_node(s, hub, "start");
                assert!(s.dialogue.as_ref().unwrap().lines.len() >= 2, "{} lacks late aside", hub.id);
                graph::choose(s, hub.node("start").unwrap().choices.len() - 1, "", None);
            }
        }
    }
}

#[test]
fn a_companions_part_needs_a_raised_companion_of_that_nature_not_one_species() {
    let mut parts_checked = 0;
    let mut natures = BTreeSet::new();
    for t in graph().threads.iter().filter(|t| !t.parts.is_empty()) {
        for p in &t.parts {
            parts_checked += 1;
            natures.insert(p.nature);
            let hub = graph().hub(&p.answer.hub).unwrap();
            let same: Vec<_> = ALL_SPECIES
                .iter()
                .filter(|sp| sp.distinctive == p.nature)
                .take(2)
                .collect();
            assert_eq!(same.len(), 2);
            let other_sp = ALL_SPECIES
                .iter()
                .find(|sp| sp.distinctive != p.nature)
                .unwrap();

            let offered = |s: &GameState| {
                graph::available(s, hub.node(&p.answer.node).unwrap())
                    .iter()
                    .any(|&(i, _)| i == p.answer.choice)
            };

            // No party: not offered.
            let mut s = GameState::new(42);
            s.party.clear();
            assert!(!offered(&s), "{}/{}", t.id, p.nature.name());

            // Unraised companion of the matching nature: not offered.
            s.party = vec![Companion::new(same[0].id, 1, 0, "shallows")];
            assert!(!offered(&s), "{}/{} unraised", t.id, p.nature.name());

            // Raised companion of a DIFFERENT nature, even taught this road: not offered.
            let mut wrong = Companion::new(other_sp.id, 1, 0, "shallows");
            wrong.roads.insert(p.nature);
            s.party = vec![wrong];
            assert!(!offered(&s), "{}/{} wrong nature", t.id, p.nature.name());

            // Two different species of the matching nature, once raised: both work!
            for (k, sp) in same.iter().enumerate() {
                let mut g = Game::ashore(42);
                let c = Companion::new(sp.id, 1, 0, "shallows");
                g.state.party = vec![c];
                g.state.lesson_due = true;
                if k == 0 {
                    // Raised via stat lesson (also teaches native road).
                    raising::answer(&mut g.state, &format!("{}:0", sp.id)).unwrap();
                } else {
                    // Raised via native road lesson directly.
                    raising::answer(&mut g.state, &format!("{}:road:{}", sp.id, p.nature.name())).unwrap();
                }
                assert!(offered(&g.state), "{}/{} with raised {}", t.id, p.nature.name(), sp.slug);

                // Pick it and confirm it is saved under this companion's slug and stays after tying.
                graph::open_node(&mut g.state, hub, &p.answer.node);
                graph::choose(&mut g.state, p.answer.choice, "", None);
                finish_active(&mut g.state);
                assert!(
                    g.state.run.heard.iter().any(|h| h.thread == t.id && h.telling == p.nature.name() && h.who == sp.slug),
                    "{}/{} did not record {}",
                    t.id,
                    p.nature.name(),
                    sp.slug
                );
                let tv = g.view().threads.into_iter().find(|v| v.question == t.question).unwrap();
                assert!(tv.accounts.iter().any(|ac| ac.who == sp.name && ac.line == p.line));

                tie_by_looking(&mut g.state, t);
                let tv = g.view().threads.into_iter().find(|v| v.question == t.question).unwrap();
                assert_eq!(tv.status, "tied");
                assert!(
                    tv.accounts.iter().any(|ac| ac.who == sp.name && ac.line == p.line),
                    "companion's part stays after looking"
                );
            }
        }
    }
    assert!(parts_checked >= 12);
    assert_eq!(natures.len(), 5, "all five distinctives should have parts");
}

#[test]
fn learnable_conditions_are_identical_across_seeds_and_repeatable() {
    let ids = ["full_bucket", "loose_gate", "milestone", "tucked_rock", "lone_ladder", "rain_glasses"];
    for seed in 0..50 {
        let g = Game::new(seed);
        for id in ids {
            assert!(
                g.state.run.marks.iter().any(|m| m.hub == id),
                "{id} missing on seed {seed}"
            );
            let h = graph().hub(id).unwrap();
            let mut s = g.state.clone();
            let tid = match id {
                "full_bucket" => "bucket",
                "loose_gate" => "gate",
                "milestone" => "milestone",
                "tucked_rock" => "rock",
                "lone_ladder" => "ladder",
                "rain_glasses" => "glasses",
                _ => unreachable!(),
            };
            let t = graph().threads.iter().find(|t| t.id == tid).unwrap();
            let tie_node = &t.tie[0].node;
            let step = h.node("start").unwrap().choices.iter().find(|c| c.target == Target::Node(tie_node.clone())).unwrap();
            set_condition_for_thread(&mut s, tid, false);
            assert!(!graph::holds(&s, &step.cond), "{id} tie open too early on seed {seed}");
            set_condition_for_thread(&mut s, tid, true);
            assert!(graph::holds(&s, &step.cond), "{id} tie shut under condition on seed {seed}");
            // Repeatable: holds again after going away and coming back.
            set_condition_for_thread(&mut s, tid, false);
            assert!(!graph::holds(&s, &step.cond));
            set_condition_for_thread(&mut s, tid, true);
            assert!(graph::holds(&s, &step.cond));
        }
    }
}

#[test]
fn old_saves_without_heard_load_and_roundtrip_cleanly() {
    let old = Game::from_save_json(include_str!("fixtures/phase1.json")).unwrap();
    assert!(old.state.run.heard.is_empty());

    let mut g = Game::ashore(42);
    let t = graph().threads.iter().find(|t| t.id == "bucket").unwrap();
    open_try(&mut g.state, t);
    g.state.run.heard.push(Heard {
        thread: "bucket".into(),
        telling: "home".into(),
        who: "oniscus-basalt".into(),
        map: "shallows".into(),
    });
    g.state.run.heard.push(Heard {
        thread: "bucket".into(),
        telling: "Gravitas".into(),
        who: "nodus-gneiss".into(),
        map: "shallows".into(),
    });
    let mut writer = ViewWriter::default();
    assert_eq!(writer.json(&g.state, g.world), g.view_json());
    let roundtrip = Game::from_save_json(&g.to_save_json()).unwrap();
    assert_eq!(roundtrip.state.run.heard, g.state.run.heard);
    assert_eq!(writer.json(&roundtrip.state, roundtrip.world), roundtrip.view_json());
}
