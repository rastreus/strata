use strata_core::graph::{self, graph, Anchor, Answer, Graph, Target, ThreadStatus};
use strata_core::{Chime, Game, GameState};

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

// A witness at graph level. Take the opening branch from start and finish
// the exchange before leaving. Rolls and conditions are the engine's own.
fn open(s: &mut GameState, a: &Answer) {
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
        let i = graph::available(s, node)
            .into_iter()
            .find(|(_, c)| c.target != Target::Leave)
            .unwrap()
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

    if !graph::is_open(s, h) || !graph::holds(s, &h.node(&a.node).unwrap().choices[a.choice].cond) {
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
                if t.tie.iter().any(|end| end.hub == a.hub) {
                    assert_eq!(t.read(&s).unwrap().status, ThreadStatus::Tied);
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
