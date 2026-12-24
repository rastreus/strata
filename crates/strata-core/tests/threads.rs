use strata_core::folk::{self, HOUR};
use strata_core::graph::{self, graph, Anchor, Answer, Cond, Graph, Target, Term, ThreadStatus};
use strata_core::state::{Companion, Heard};
use strata_core::{species_by_id, Chime, Distinctive, Game, GameState, ALL_SPECIES};

fn answer(s: &mut GameState, i: usize) {
    let (_, node) = graph::active_node(s).unwrap();
    assert!(graph::holds(s, &node.choices[i].cond));
    graph::choose(s, i, "shallows", None);
}

fn start(s: &mut GameState, id: &str) {
    let h = graph().hub(id).unwrap();
    assert!(graph::is_open(s, h));
    graph::open_node(s, h, "start");
}

#[test]
fn a_phase_one_letter_is_the_one_that_reaches_the_desk() {
    // 8c87d0c, befriend 42, just after finishing the letter on the pier.
    let mut game = Game::from_save_json(include_str!("fixtures/phase1.json")).unwrap();
    let s = &mut game.state;
    let first = graph::threads(s).pop().unwrap();
    assert_eq!(first.thread.id, "letter");
    assert_eq!(first.status, ThreadStatus::Loose);
    start(s, "writing_desk");
    answer(s, 0);
    let last = graph::threads(s).pop().unwrap();
    assert!(std::ptr::eq(first.thread, last.thread));
    assert_eq!(last.opened, first.opened);
    assert_eq!(last.status, ThreadStatus::Tied);
    assert_eq!(last.tied, Some(s.run.decisions.len() - 1));
    s.run.decisions.last_mut().unwrap().unpicked = true;
    s.run.closed.insert("writing_desk".into());
    assert_eq!(first.thread.read(s).unwrap().status, ThreadStatus::GoneBy);
    s.run.closed.remove("writing_desk");
    assert_eq!(first.thread.read(s).unwrap().status, ThreadStatus::Loose);
    s.run.decisions[first.opened].unpicked = true;
    assert!(first.thread.read(s).is_none());
}

#[test]
fn a_turn_belongs_between_the_two_answers() {
    let mut s = GameState::new(42);
    start(&mut s, "pier_letter");
    answer(&mut s, 1);
    answer(&mut s, 0);
    start(&mut s, "letter_due");
    answer(&mut s, 0);
    answer(&mut s, 0);
    start(&mut s, "writing_desk");
    answer(&mut s, 1);
    let f = graph::threads(&s).pop().unwrap();
    assert_eq!((f.opened, f.turned, f.tied), (0, Some(2), Some(4)));
    s.run.decisions[2].unpicked = true;
    assert_eq!(f.thread.read(&s).unwrap().turned, None);
}

#[test]
fn malformed_threads_fail_at_parse_time() {
    let mut g = Graph::default();
    let hub = "@mark a map=sky always\n:start\n* A -> end\n* B -> end\n* Later -> leave";
    graph::parse::parse_into(&mut g, "test", hub).unwrap();
    let valid = "@thread t\nquestion Why?\nopen a/start/0\ntie a/start/1\nkept Because.";
    for bad in [
        "b/start/0",
        "a/missing/0",
        "a/start/1",
        "a/start/2",
        "a/start/3",
        "a/start/x",
    ] {
        assert!(
            graph::parse::parse_into(&mut g, "test", &valid.replace("a/start/0", bad)).is_err()
        );
    }
    graph::parse::parse_into(&mut g, "test", valid).unwrap();
    assert!(graph::parse::parse_into(&mut g, "test", valid).is_err());
}

/// Sets the clock, chimes, or lead companion so a learnable condition holds,
/// without touching the seed or bypassing the graph.
fn satisfy_cond(s: &mut GameState, cond: &Cond) {
    if graph::holds(s, cond) {
        return;
    }
    let mut want_hour = None;
    let mut avoid_hour = None;
    let mut want_market = None;
    let mut want_lead = None;
    let mut avoid_lead = None;
    let mut want_road = None;
    let mut avoid_road = None;
    let mut min_chimes = None;
    let mut max_chimes = None;
    for lit in cond.clauses.iter().filter_map(|c| c.first()) {
        match lit.term {
            Term::Hour(h) => {
                if lit.negated { avoid_hour = Some(h); } else { want_hour = Some(h); }
            }
            Term::Market => want_market = Some(!lit.negated),
            Term::Lead(d) => {
                if lit.negated { avoid_lead = Some(d); } else { want_lead = Some(d); }
            }
            Term::Road(d) => {
                if lit.negated { avoid_road = Some(d); } else { want_road = Some(d); }
            }
            Term::Chimes(n) => {
                if lit.at_most { max_chimes = Some(n); } else { min_chimes = Some(n); }
            }
            _ => {}
        }
    }
    if want_hour.is_some() || avoid_hour.is_some() || want_market.is_some() {
        let day = match want_market {
            Some(true) => 2,
            Some(false) => 1,
            None => 1,
        };
        let hour = match want_hour {
            Some(folk::Hour::Morning) => 0,
            Some(folk::Hour::Noon) => 1,
            Some(folk::Hour::Evening) => 2,
            None => match (want_market, avoid_hour) {
                (Some(true), _) => 0,
                (_, Some(folk::Hour::Morning)) => 1,
                (_, Some(folk::Hour::Evening)) => 0,
                _ => 0,
            },
        };
        s.run.clock = Some((day - 1) * 3 * HOUR + hour * HOUR);
    }
    if let Some(d) = want_lead {
        let sp = ALL_SPECIES.iter().find(|sp| sp.distinctive == d).unwrap();
        let mut c = Companion::new(sp.id, 1, 0, "shallows");
        if want_road == Some(d) {
            c.roads.insert(d);
        }
        s.party = vec![c];
    } else if let Some(d) = avoid_lead {
        let other = Distinctive::ALL.into_iter().find(|&o| o != d && avoid_road != Some(o)).unwrap();
        let sp = ALL_SPECIES.iter().find(|sp| sp.distinctive == other).unwrap();
        s.party = vec![Companion::new(sp.id, 1, 0, "shallows")];
    } else if let Some(d) = want_road {
        if s.party.is_empty() {
            let sp = ALL_SPECIES.iter().find(|sp| sp.distinctive == d).unwrap();
            s.party = vec![Companion::new(sp.id, 1, 0, "shallows")];
        }
        s.party[0].roads.insert(d);
    }
    if let Some(d) = avoid_road {
        if let Some(c) = s.party.first_mut() {
            c.roads.remove(&d);
            if species_by_id(c.species_id).distinctive == d && want_lead.is_none() {
                c.roads.remove(&d);
            }
        }
    }
    if let Some(min) = min_chimes {
        for &(ch, _) in &ROADS {
            if s.player.chimes.len() as i32 >= min { break; }
            s.player.chimes.insert(ch);
        }
    }
    if let Some(max) = max_chimes {
        if (s.player.chimes.len() as i32) > max {
            s.player.chimes.clear();
        }
    }
}

// A witness at graph level. Take the opening branch from start and finish
// the exchange before leaving. Rolls and conditions are the engine's own.
fn open(s: &mut GameState, a: &Answer) {
    let h = graph().hub(&a.hub).unwrap();
    let target_cond = &h.node(&a.node).unwrap().choices[a.choice].cond;
    if a.node != "start" {
        if let Some(step) = h.node("start").unwrap().choices.iter().find(|c| c.target == Target::Node(a.node.clone())) {
            satisfy_cond(s, &step.cond);
        }
    } else {
        satisfy_cond(s, target_cond);
    }
    start(s, &a.hub);
    if a.node != "start" {
        let (_, node) = graph::active_node(s).unwrap();
        let i = node
            .choices
            .iter()
            .position(|c| c.target == Target::Node(a.node.clone()))
            .unwrap();
        answer(s, i);
    }
    assert_eq!(graph::active_node(s).unwrap().1.id, a.node);
    answer(s, a.choice);
    while let Some((_, node)) = graph::active_node(s) {
        let avail = graph::available(s, node);
        let i = avail
            .iter()
            .find(|(_, c)| c.target != Target::Leave)
            .unwrap_or(&avail[0])
            .0;
        answer(s, i);
    }
}

// A witness in Grown, Stone, Deep, Sky order. Stop for marks before
// the local parley. Revisit earlier countries after the fourth note for
// delayed marks. The physical walk is covered by the graph suite.
const ROADS: [(Chime, &str); 4] = [
    (Chime::Growth, "radix_parley"),
    (Chime::Stone, "chorus_parley"),
    (Chime::Deep, "cetus_parley"),
    (Chime::Sky, "custos_parley"),
];

fn hear(s: &mut GameState, (road, parley): (Chime, &str)) {
    s.player.chimes.insert(road);
    s.run.closed.insert(parley.into());
}

fn reach_opening(s: &mut GameState, a: &Answer) {
    let h = graph().hub(&a.hub).unwrap();
    let place = match &h.anchor {
        Anchor::Mark { map } => map.as_str(),
        _ => h.id.as_str(),
    };
    let heard = match place {
        "shallows" | "cottage" | "cairn_study" | "lost_line" => 0,
        "grown" | "conservatory" | "find_seventh" => 0,
        "stone" => 1,
        "deep" => 2,
        "sky" => 3,
        "mend_frame" | "quiet_rim" => 4,
        _ => panic!("place {place} on the route"),
    };
    for road in &ROADS[..heard] {
        hear(s, *road);
    }
}

fn tie(s: &mut GameState, ties: &[Answer]) -> bool {
    for &road in &ROADS[s.player.chimes.len()..] {
        if ties.iter().any(|a| a.hub == road.1 && try_answer(s, a)) {
            return true;
        }
        hear(s, road);
    }
    ties.iter()
        .any(|a| a.hub != "mentor_lesson" && try_answer(s, a))
}

fn try_answer(s: &mut GameState, a: &Answer) -> bool {
    let h = graph().hub(&a.hub).unwrap();
    if !graph::is_open(s, h) {
        return false;
    }
    let cond = if a.node == "start" {
        &h.node(&a.node).unwrap().choices[a.choice].cond
    } else {
        match h.node("start").unwrap().choices.iter().find(|c| c.target == Target::Node(a.node.clone())) {
            Some(c) => &c.cond,
            None => return false,
        }
    };
    let saved = (s.run.clock, s.party.clone());
    satisfy_cond(s, cond);
    if !graph::holds(s, cond) {
        (s.run.clock, s.party) = saved;
        return false;
    }
    open(s, a);
    true
}

#[test]
fn every_opening_has_a_playable_answer_over_ten_thousand_deals() {
    assert!(graph().threads.len() >= 20);
    for t in &graph().threads {
        for a in &t.open {
            let h = graph().hub(&a.hub).unwrap();
            let mut seen = false;
            for seed in 0..10_000 {
                if !graph::seed::present(seed, h) {
                    continue;
                }
                seen = true;
                let mut s = GameState::new(seed);
                reach_opening(&mut s, a);
                open(&mut s, a);
                if t.read(&s).unwrap().status == ThreadStatus::Tied {
                    assert!(t.tie.iter().any(|end| end.hub == a.hub));
                    continue;
                }
                assert_eq!(t.read(&s).unwrap().status, ThreadStatus::Loose);
                assert!(tie(&mut s, &t.tie), "{} {a:?} seed {seed}", t.id);
                assert_eq!(t.read(&s).unwrap().status, ThreadStatus::Tied);
            }
            assert!(seen, "{a:?}");
        }
    }
}

#[test]
fn a_keeper_passed_early_still_leaves_an_answer() {
    for (keeper, id) in [
        ("radix_parley", "vote"),
        ("chorus_parley", "quarry"),
        ("baiulus_strap", "floor"),
        ("libra_scale", "credit"),
        ("mentor_lesson", "stone"),
    ] {
        let t = graph().threads.iter().find(|t| t.id == id).unwrap();
        assert!(t.turn.iter().chain(&t.tie).any(|a| a.hub == keeper));
        for a in &t.open {
            let h = graph().hub(&a.hub).unwrap();
            let seed = (0..10_000).find(|&n| graph::seed::present(n, h)).unwrap();
            let mut s = GameState::new(seed);
            reach_opening(&mut s, a);
            s.run.closed.insert(keeper.into());
            open(&mut s, a);
            assert_eq!(t.read(&s).unwrap().status, ThreadStatus::Loose);
            assert!(tie(&mut s, &t.tie), "{keeper}");
            assert_eq!(t.read(&s).unwrap().status, ThreadStatus::Tied);
            assert!(s.run.closed.contains(keeper));
        }
    }
}

#[test]
fn a_loose_story_changes_in_one_detail_abroad_and_stops_when_settled() {
    use strata_core::folk;
    for t in &graph().threads {
        let local: Vec<_> = t.local.split_whitespace().collect();
        let away: Vec<_> = t.away.split_whitespace().collect();
        assert_eq!(local.len(), away.len());
        assert_eq!(
            local
                .iter()
                .zip(away.iter())
                .filter(|(a, b)| a != b)
                .count(),
            1,
            "{}",
            t.id
        );
        let a = &t.open[0];
        let h = graph().hub(&a.hub).unwrap();
        let seed = (0..10_000).find(|&n| graph::seed::present(n, h)).unwrap();
        let mut s = GameState::new(seed);
        reach_opening(&mut s, a);
        open(&mut s, a);
        let home = match &h.anchor {
            Anchor::Mark { map } => map.as_str(),
            _ => match h.id.as_str() {
                "lost_line" => "cairn_study",
                "find_seventh" => "conservatory",
                "mend_frame" => "quiet_rim",
                _ => unreachable!(),
            },
        };
        s.run.clock = Some(300);
        s.player.map_id = home.into();
        assert_eq!(folk::gossip(&s, "hydra"), Some(t.local.as_str()));
        s.player.map_id = if home == "deep" { "grown" } else { "deep" }.into();
        assert_eq!(folk::gossip(&s, "hydra"), Some(t.away.as_str()));
        assert!(tie(&mut s, &t.tie));
        assert_ne!(folk::gossip(&s, "hydra"), Some(t.away.as_str()));
    }
}

#[test]
fn one_question_fits_the_tellers_existing_lines() {
    use strata_core::folk;
    let mut s = GameState::new(42);
    s.player.map_id = "shallows".into();
    s.run.clock = Some(900);
    let before = folk::talk(&s, "hydra").unwrap().lines.len();
    for mark in ["pier_letter", "tide_pool"] {
        start(&mut s, mark);
        answer(&mut s, 0);
        answer(&mut s, 0);
    }
    let loose = graph::threads(&s);
    assert_eq!(loose.len(), 2);
    let said = folk::talk(&s, "hydra").unwrap().lines;
    assert_eq!(said.len(), before);
    let words = said.join(" ");
    assert_eq!(
        loose
            .iter()
            .filter(|f| words.contains(&f.thread.local))
            .count(),
        1
    );
    assert!(words.contains(folk::gossip(&s, "hydra").unwrap()));

    // Any teller may draw the longest variant, even when there isn't
    // a separate pause for news. Check the assembled line in that case.
    let longest = graph()
        .threads
        .iter()
        .flat_map(|t| [&t.local, &t.away])
        .map(|line| line.chars().count())
        .max()
        .unwrap();
    s.run.planks = folk::PLANKS;
    for hour in 0..21 {
        s.run.clock = Some(hour * folk::HOUR);
        for id in [
            "hydra", "catena", "oniscus", "nodus", "filix", "clathrus", "lacuna", "rota",
            "polypus", "stilla", "cometes",
        ] {
            let line = folk::gossip(&s, id).unwrap();
            let d = folk::talk(&s, id).unwrap();
            for text in &d.lines {
                if text.contains(line) {
                    assert!(
                        text.chars().count() - line.chars().count() + longest <= 215,
                        "{text}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_road_alone_and_the_long_way_both_finish() {
    use strata_core::pilot::{Pilot, Profile};
    for seed in [42, 7, 1234] {
        let mut road = Pilot::new(seed, Profile::Befriend);
        road.direct = true;
        let mut seeker = Pilot::new(seed, Profile::Befriend);
        let a = road.run().unwrap();
        let b = seeker.run().unwrap();
        assert_eq!((a.beats, b.beats), (12, 12));
        assert!(road.game.state.run.rewarded.is_empty());
        assert!(!seeker.game.state.run.rewarded.is_empty());
        assert!((a.lessons..=a.lessons + 6).contains(&b.lessons));
        assert!((a.level..=a.level + 4).contains(&b.level));
    }
}

#[test]
fn only_the_first_tie_pays_and_training_caps_it() {
    use strata_core::raising;
    let mut game = Game::from_save_json(include_str!("fixtures/phase1.json")).unwrap();
    game.state.lesson_due = false;
    let mut loose = game.state.clone();
    loose.run.decisions.clear();
    start(&mut loose, "writing_desk");
    answer(&mut loose, 0);
    assert!(!loose.lesson_due && loose.run.rewarded.is_empty());

    let mut capped = game.state.clone();
    capped.run.seeking_hours = 1;
    start(&mut capped, "writing_desk");
    answer(&mut capped, 0);
    assert!(!capped.lesson_due);
    assert_eq!(capped.run.seeking_hours, 1);

    let s = &mut game.state;
    start(s, "writing_desk");
    answer(s, 0);
    assert!(s.lesson_due);
    assert_eq!(s.run.seeking_hours, 1);
    answer(s, 0);
    raising::rest(s);
    raising::after_rest(s);
    assert_eq!(s.dialogue.as_ref().unwrap().id, "lesson_who");
    raising::answer(s, "4:0").unwrap();
    assert!(!s.lesson_due);
    let mut s = Game::from_save_json(&game.to_save_json()).unwrap().state;
    s.player.chimes.insert(Chime::Stone);
    s.run.decisions.iter_mut().filter(|d| d.hub == "writing_desk").for_each(|d| d.unpicked = true);
    s.run.closed.remove("writing_desk");
    start(&mut s, "writing_desk");
    answer(&mut s, 0);
    assert!(!s.lesson_due);
    assert_eq!(s.run.seeking_hours, 1);
}

#[test]
fn no_condition_can_charge_for_seeking() {
    for name in ["standing:grown", "rewarded", "seeking_hours", "lesson_due", "familiar:grown", "weave", "heard"] {
        assert!(graph::parse::parse_cond(&format!("{name}>=1")).is_err());
    }
    let a = GameState::new(42);
    let mut b = a.clone();
    b.lesson_due = true;
    b.run.seeking_hours = 5;
    b.run.rewarded.extend(graph().threads.iter().map(|t| t.id.clone()));
    b.run.heard.push(Heard {
        thread: "bucket".into(),
        telling: "home".into(),
        who: "oniscus-basalt".into(),
        map: "shallows".into(),
    });
    for map in strata_core::World::shared().maps.keys() {
        b.run.standing.insert(map.clone(), 9);
    }
    for h in &graph().hubs {
        assert_eq!(graph::is_open(&a, h), graph::is_open(&b, h));
        for c in h.nodes.iter().flat_map(|n| &n.choices) {
            assert_eq!(graph::holds(&a, &c.cond), graph::holds(&b, &c.cond));
        }
    }
    assert_eq!(graph::resolve_ending(&a).id, graph::resolve_ending(&b).id);
}

#[test]
fn every_tie_can_be_told_and_every_country_recognises_its_own() {
    use strata_core::folk;
    let mut s = GameState::new(42);
    s.run.clock = Some(900);
    for (home, id) in [
        ("shallows", "hydra"), ("grown", "filix"), ("stone", "rota"),
        ("deep", "stilla"), ("sky", "cometes"),
    ] {
        s.player.map_id = home.into();
        folk::heard(&mut s, id);
        assert!(folk::talk(&s, id).unwrap().choices.is_empty());
        s.run.standing.insert(home.into(), 1);
        let d = folk::talk(&s, id).unwrap();
        let more = folk::answer(&mut s, &d.choices[1].next_id).unwrap().0;
        assert_ne!(more.lines, d.lines);
    }
    for t in &graph().threads {
        let a = &t.open[0];
        let seed = (0..10_000).find(|&seed| graph::seed::present(seed, graph().hub(&a.hub).unwrap())).unwrap();
        let mut s = GameState::new(seed);
        reach_opening(&mut s, a);
        open(&mut s, a);
        if t.read(&s).unwrap().tied.is_none() {
            assert!(tie(&mut s, &t.tie));
        }
        assert!(s.run.rewarded.contains(&t.id));
        s.player.map_id = "deep".into();
        s.run.clock = Some(900);
        folk::heard(&mut s, "stilla");
        let d = folk::talk(&s, "stilla").unwrap();
        let c = d.choices.iter().find(|c| c.label == t.say).unwrap();
        assert!(!t.say.is_empty());
        assert_eq!(folk::answer(&mut s, &c.next_id).unwrap().0.lines, [t.reply.clone()]);
    }
}

#[test]
fn a_place_remembers_people_marks_and_answers_and_an_old_save_catches_up() {
    use strata_core::folk;
    let mut s = GameState::new(42);
    s.player.map_id = "stone".into();
    folk::heard(&mut s, "stall");
    assert!(s.run.familiar.is_empty(), "a stall is not somebody");
    folk::heard(&mut s, "rota");
    folk::heard(&mut s, "rota");
    assert_eq!(s.run.familiar["stone"].iter().collect::<Vec<_>>(), ["met:rota"]);

    // As a save from before this was kept: the answers are there and the places are not.
    let mut game = Game::from_save_json(include_str!("fixtures/phase1.json")).unwrap();
    let s = &mut game.state;
    let desk = s.run.marks.iter().find(|m| m.hub == "writing_desk").unwrap().map.clone();
    start(s, "writing_desk");
    answer(s, 0);
    let due = s.lesson_due;
    let mut old: serde_json::Value = serde_json::from_str(&game.to_save_json()).unwrap();
    for key in ["familiar", "rewarded", "seeking_hours"] {
        old["run"].as_object_mut().unwrap().remove(key).unwrap();
    }
    let back = Game::from_save_json(&old.to_string()).unwrap();
    let known = &back.state.run.familiar[&desk];
    assert!(known.contains("read:writing_desk") && known.contains("tied:letter"));
    // It is remembered, and not paid for a second time.
    assert_eq!(back.state.lesson_due, due);
    assert_eq!(back.state.run.seeking_hours, 0);
    let again = Game::from_save_json(&back.to_save_json()).unwrap();
    assert_eq!(again.state.run.familiar, back.state.run.familiar);
}
