use strata_core::graph::{graph, seed};
use strata_core::state::Decision;
use strata_core::view::ViewWriter;
use strata_core::{Game, StoryBeat};

#[test]
fn only_a_closed_beat_has_a_name_and_line() {
    let mut game = Game::ashore(42);
    let mut writer = ViewWriter::default();
    for beat in StoryBeat::ALL {
        game.state.advance_beat(beat);
        let view = game.view();
        assert_eq!(view.current_beat_label, beat.question());
        assert!(beat.question().ends_with('?'));
        for (row, b) in view.beats.iter().zip(StoryBeat::ALL) {
            assert_eq!(row.question, (b == beat).then(|| b.question()));
            if b.index() < beat.index() {
                assert_eq!((row.label, row.summary), (b.label(), b.summary()));
            } else {
                assert_eq!((row.label, row.summary), ("", ""));
                assert!(!game.view_json().contains(b.label()), "{}", b.label());
            }
        }
        assert_eq!(writer.json(&game.state, game.world), game.view_json());
    }
    game.state.set_flag("elixir_returned");
    assert_eq!(writer.json(&game.state, game.world), game.view_json());
    assert!(game
        .view()
        .beats
        .iter()
        .all(|b| !b.label.is_empty() && b.question.is_none()));
}

#[test]
fn the_page_follows_discovery_closure_and_unpicking_in_an_old_save() {
    let mut game = Game::from_save_json(include_str!("fixtures/phase1.json")).unwrap();
    let mut writer = ViewWriter::default();
    let mut check = |g: &Game| {
        assert_eq!(writer.json(&g.state, g.world), g.view_json());
        g.view().threads
    };
    let first = check(&game);
    assert_eq!(first[0].question, "Who else has tea in my house?");
    assert_eq!(first[4].place, "Tide Village");
    assert_eq!(first[4].status, "loose");
    assert_eq!(first[4].kept, None);
    game.state.run.closed.insert("writing_desk".into());
    let faded = check(&game);
    assert_eq!(faded[4].status, "gone-by");
    assert_eq!(faded[4].question, first[4].question);
    assert_eq!(faded[4].kept, None);
    game.state.run.decisions.push(Decision {
        hub: "writing_desk".into(),
        node: "start".into(),
        choice: 0,
        unpicked: false,
    });
    let tied = check(&game);
    assert_eq!(tied[4].status, "tied");
    assert_eq!(tied[4].question, first[4].question);
    assert!(tied[4].kept.is_some());
    assert_eq!(tied[0].question, "Who else has tea in my house?");
    game.state.run.decisions.last_mut().unwrap().unpicked = true;
    assert_eq!(check(&game)[4].status, "gone-by");
}

#[test]
fn the_page_only_keeps_questions_dealt_with_an_answer() {
    // Replay the same addresses under different deals, including absent marks.
    // threads.rs independently plays the actual closers over 10,000 deals.
    let mut game = Game::ashore(42);
    let mut writer = ViewWriter::default();
    for t in &graph().threads {
        let a = &t.open[0];
        game.state.run.decisions.push(Decision {
            hub: a.hub.clone(),
            node: a.node.clone(),
            choice: a.choice,
            unpicked: false,
        });
    }
    for n in 0..100 {
        game.state.seed = n;
        let present = |a: &str| seed::present(n, graph().hub(a).unwrap());
        let expected: Vec<_> = graph()
            .threads
            .iter()
            .filter(|t| present(&t.open[0].hub) && t.tie.iter().any(|a| present(&a.hub)))
            .map(|t| t.question.as_str())
            .collect();
        let page = game.view();
        assert_eq!(
            page.threads.iter().map(|t| t.question).collect::<Vec<_>>(),
            expected
        );
        assert_eq!(writer.json(&game.state, game.world), game.view_json());
    }
}
