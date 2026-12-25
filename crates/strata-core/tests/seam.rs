//! The laws of the seam, in PLAYDATE.md, that a machine can hold.
use std::path::Path;

use strata_core::pilot::{Pilot, Profile};
use strata_core::seam::{Command, Cue, Event, Kept, Session, ViewWriter};
use strata_core::BattleOutcome;

fn read(file: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

fn text(part: &impl serde::Serialize) -> String {
    serde_json::to_string(part).unwrap()
}

/// `Session` keeps its state to itself, so the compiler holds most of this. What is left is a
/// shell that opens the `Game` instead.
#[test]
fn a_shell_names_nothing_of_the_core_but_the_seam() {
    for shell in ["../strata-wasm/src/lib.rs", "../strata-cli/src/play.rs", "../../perf/playdate/src/main.rs"] {
        let text = read(shell);
        assert!(text.contains("strata_core::seam::"), "{shell} goes by the seam");
        for at in text.match_indices("strata_core::").map(|(at, _)| &text[at..]) {
            assert!(at.starts_with("strata_core::seam::"), "{shell}: {}", at.lines().next().unwrap());
        }
    }
}

/// Clocks, files, printing and threads are a shell's. Tests may have them.
#[test]
fn the_core_asks_for_nothing_but_memory() {
    assert!(read("src/lib.rs").contains("#![no_std]"));
    let manifest = read("Cargo.toml");
    let needs = manifest.split("[dependencies]").nth(1).unwrap();
    for line in needs.lines().filter(|l| l.contains('=')) {
        assert!(line.contains("default-features = false"), "{line}");
    }
}

/// A part that `changed` says is as it was, is; and the parts make up the whole.
#[test]
fn what_has_not_changed_need_not_be_asked_for_again() {
    let mut pilot = Pilot::new(42, Profile::Opportunist);
    pilot.run().unwrap();
    let mut g = Session::new(42);
    let mut kept = Kept::default();
    let first = g.changed(&mut kept);
    assert!(first.tiles && first.entities && first.bestiary && first.threads, "at first everything is new");
    assert_eq!(g.changed(&mut kept), Default::default(), "and asked again, nothing is");

    let parts = |g: &Session| [
        text(&g.entities()), text(&g.party()), text(&g.sanctuary()), text(&g.items()), text(&g.beats()),
        text(&g.bestiary()), text(&g.flags().collect::<Vec<_>>()), text(&g.decisions()), text(&g.threads()),
    ];
    let mut seen = parts(&g);
    let (mut quiet, mut asked) = (0, 0);
    for cmd in pilot.trace.iter().cloned() {
        g.tell(cmd);
        let new = g.changed(&mut kept);
        let now = parts(&g);
        let told = [
            new.entities, new.party, new.sanctuary, new.items, new.beats,
            new.bestiary, new.flags, new.decisions, new.threads,
        ];
        for i in 0..told.len() {
            assert!(told[i] || seen[i] == now[i], "part {i} changed and nobody said");
            quiet += !told[i] as usize;
            asked += 1;
        }
        seen = now;
    }
    assert!(quiet * 10 > asked * 9, "most of the view stays as it was: {quiet} of {asked}");

    let whole = serde_json::to_value(g.view()).unwrap();
    let names = ["party", "sanctuary", "items", "beats", "bestiary", "flags", "decisions", "threads"];
    assert_eq!(whole["map"]["entities"].to_string(), seen[0].parse::<serde_json::Value>().unwrap().to_string());
    for (i, name) in names.iter().enumerate() {
        assert_eq!(whole[name], seen[i + 1].parse::<serde_json::Value>().unwrap(), "{name}");
    }
    let mut glance = serde_json::to_value(g.glance()).unwrap();
    for name in names {
        glance[name] = whole[name].clone();
    }
    glance["map"]["tiles"] = whole["map"]["tiles"].clone();
    glance["map"]["entities"] = whole["map"]["entities"].clone();
    assert_eq!(glance, whole, "a glance leaves out the parts, and nothing else");
}

/// The browser matches on these by how they are spelled.
#[test]
fn cues_and_events_are_spelled_as_they_were() {
    let cues = [
        Cue::Blip, Cue::Confirm, Cue::Cancel, Cue::Step, Cue::Door, Cue::Heal, Cue::Hit, Cue::Trust, Cue::Tame,
        Cue::Chime, Cue::Victory,
    ];
    assert_eq!(text(&cues), r#"["blip","confirm","cancel","step","door","heal","hit","trust","tame","chime","victory"]"#);
    let events = [
        Event::NewGame, Event::Hour, Event::Victory, Event::Talk("a".into()), Event::Mark("b"), Event::Decide("c".into()),
        Event::Chest("d".into()), Event::Warp("e".into()), Event::Encounter("f"), Event::BossBattle("g"),
        Event::BattleEnd(BattleOutcome::WonFight),
    ];
    assert_eq!(text(&events), concat!(
        r#"["new_game","hour","victory","talk:a","mark:b","decide:c","chest:d","warp:e","encounter:f","boss_battle:g","#,
        r#""battle_end:WonFight"]"#
    ));
}

/// A save goes out and comes back by the seam, and a bad one leaves the shell's game alone.
#[test]
fn a_shell_keeps_the_journey_as_text() {
    let mut g = Session::ashore(7);
    g.tell(Command::Move(strata_core::seam::Dir::Right));
    let kept = g.save();
    let back = Session::open(&kept).unwrap();
    assert_eq!(back.save(), kept);
    let (mut a, mut b) = (String::new(), String::new());
    ViewWriter::default().write(&g, &mut a);
    ViewWriter::default().write(&back, &mut b);
    assert_eq!(a, b);
    assert!(Session::open("{}").is_err());
}
