use strata_core::dialogue::{preview_npc_dialogue, start_npc_dialogue};
use strata_core::{Game, KeyItem, StoryBeat};

fn shore(line: &str) {
    for secret in [
        "mola",
        "the sleeper",
        "too deeply",
        "sleeps too hard",
        "out of tune",
        "deep asleep",
        "wake her",
        "waking chord",
        "quiet rim",
    ] {
        assert!(!line.to_lowercase().contains(secret), "{line}");
    }
}

#[test]
fn the_shore_keeps_its_answers_even_on_a_second_visit() {
    for beat in StoryBeat::ALL.into_iter().filter(|b| b.act_number() == 1) {
        shore(beat.question());
        shore(beat.label());
        shore(beat.summary());
    }
    shore(KeyItem::FieldGlass.desc());

    let mut g = Game::ashore(42);
    for flag in [
        None,
        Some("called_to_adventure"),
        Some("refusal_seen"),
        Some("mentor_met"),
    ] {
        if let Some(flag) = flag {
            g.state.set_flag(flag);
        }
        for place in [
            "doorstep",
            "doorstep_pier",
            "shallows",
            "cottage",
            "cairn_study",
        ] {
            let map = g.world.map(place);
            g.state.player.map_id = place.into();
            for sign in &map.signs {
                shore(&sign.text);
            }
            for npc in &map.npcs {
                let (d, _) = preview_npc_dialogue(&g.state, &npc.id).unwrap();
                shore(&d.speaker);
                for line in &d.lines {
                    shore(line);
                }
                for choice in &d.choices {
                    shore(&choice.label);
                }
            }
        }
    }
}

#[test]
fn a_save_mid_sentence_resumes_on_the_same_line_without_the_old_answer() {
    for (npc, index, old) in [
        ("roundel_shrine", 2, "Mola Strata has slept too deeply."),
        (
            "nautilus_mentor",
            1,
            "Mola Strata dreams beneath all sixty-four shapes.",
        ),
    ] {
        let mut g = Game::ashore(42);
        if npc == "nautilus_mentor" {
            g.state.set_flag("called_to_adventure");
            g.state.set_flag("refusal_seen");
        }
        start_npc_dialogue(&mut g.state, npc).unwrap();
        g.state.dialogue.as_mut().unwrap().line_idx = index;
        let expected = g.to_save_json();
        g.state.dialogue.as_mut().unwrap().lines[index] = old.into();
        let resumed = Game::from_save_json(&g.to_save_json()).unwrap();
        assert_eq!(resumed.to_save_json(), expected);
    }
}
