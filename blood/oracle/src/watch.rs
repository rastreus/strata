//! What a shell is shown. A script is played here through Rust's seam and by `blood/shell` through
//! Blood's, one `Session` to a script, and after every look the two views have to be the same
//! bytes: a fresh one the same as Rust's fresh one, and a kept one the same as Rust's kept one. A view is 25 KB and there are hundreds of thousands, so they go down the pipe as they
//! are made and `gate.mjs` holds each to what Blood hands over at that moment.
use std::panic::{catch_unwind, AssertUnwindSafe};

use serde_json::{json, Value};
use strata_core::pilot::{Pilot, Profile};
use strata_core::seam::{Changed, Glance, Kept, Session, TileKind, ViewWriter};
use strata_core::{Command, Game};

use crate::corpus::{Corpus, WATCH};
use crate::play::spelled;

/// A thing to do, as a line of the script says it.
pub enum Line {
    Begin(u64),
    Ashore(u64),
    Open(String),
    Tell(Command),
    /// Look, and hand over the page, the writer's text and a fresh view, or fewer of them.
    Look(&'static str),
    Ground,
    PutAway,
}
use Line::*;

impl Line {
    fn text(&self) -> String {
        match self {
            Begin(seed) => format!("Begin|{seed}"),
            Ashore(seed) => format!("Ashore|{seed}"),
            Open(save) => format!("Open|{save}"),
            Tell(cmd) => spelled(cmd),
            Look(how) => format!("Look|{how}"),
            Ground => "Ground".into(),
            PutAway => "PutAway".into(),
        }
    }
}

// What is handed over, as `shell/shell.blood` numbers it.
const TOLD: u8 = 0;
const NEW: u8 = 1;
const PAGE: u8 = 2;
const WRITTEN: u8 = 3;
const FRESH: u8 = 4;
const GROUND: u8 = 5;
const SAVED: u8 = 6;
const REFUSED: u8 = 7;
const KIND: u8 = 8;
const DONE: u8 = 255;

fn bits(new: Changed) -> Vec<u8> {
    [new.tiles, new.entities, new.party, new.sanctuary, new.items, new.beats, new.bestiary, new.flags, new.decisions, new.threads]
        .map(|b| b'0' + b as u8).to_vec()
}

fn letter(t: TileKind) -> u8 {
    t.to_char() as u8
}

fn ground(g: &Session) -> Vec<u8> {
    let map = g.glance().map;
    let mut out = Vec::new();
    for y in -1..=map.height {
        for x in -1..=map.width {
            out.extend([letter(g.tile(x, y)), b'0' + g.walkable(x, y) as u8]);
        }
        out.push(b'\n');
    }
    out
}

/// What Rust's shell has.
struct Shell {
    game: Session,
    kept: Kept,
    /// Rust has no page kept in parts, but its writer keeps its text by the same rule.
    page: ViewWriter,
    writer: ViewWriter,
}

impl Shell {
    fn new() -> Self {
        Self { game: Session::new(0), kept: Kept::default(), page: ViewWriter::default(), writer: ViewWriter::default() }
    }
}

/// One line of a script, and what there is to hand over for it.
fn take(s: &mut Shell, line: &Line, give: &mut dyn FnMut(u8, &[u8])) {
    let g = &mut s.game;
    match line {
        Begin(seed) => *g = Session::new(*seed),
        Ashore(seed) => *g = Session::ashore(*seed),
        Open(save) => match Session::open(save) {
            Ok(new) => *g = new,
            Err(why) => give(REFUSED, why.as_bytes()),
        },
        Tell(cmd) => give(TOLD, &serde_json::to_vec(&g.tell(cmd.clone())).unwrap()),
        // Nothing is handed over, and both have looked.
        Look("") => {
            g.changed(&mut s.kept);
            s.page.write(g, &mut String::new());
        }
        Look(how) => {
            give(NEW, &bits(g.changed(&mut s.kept)));
            let fresh = serde_json::to_string(&g.view()).unwrap();
            give(FRESH, fresh.as_bytes());
            // Nothing at all where the kept one is the fresh one, as it should be.
            let mut out = String::new();
            for (what, writer) in [(PAGE, &mut s.page), (WRITTEN, &mut s.writer)] {
                if what == PAGE || how.contains('w') {
                    writer.write(g, &mut out);
                    give(what, if out == fresh { b"" } else { out.as_bytes() });
                }
            }
        }
        Ground => give(GROUND, &ground(g)),
        PutAway => {
            let save = g.save();
            give(SAVED, save.as_bytes());
            *g = Session::open(&save).unwrap();
        }
    }
}

/// Plays a script and sends it with everything that came of it.
pub fn script(c: &mut Corpus, label: &str, lines: &[Line]) {
    let text = lines.iter().map(Line::text).collect::<Vec<_>>().join("\n");
    c.case(label, WATCH, 0, text.as_bytes(), &[]);
    let mut shell = Shell::new();
    let mut was = shell.game.glance();
    for (n, line) in lines.iter().enumerate() {
        if let (Look(""), Some(Tell(cmd))) = (line, n.checked_sub(1).map(|n| &lines[n])) {
            let now = shell.game.glance();
            c.hand(KIND, kind(&was, &now, cmd).as_bytes());
            was = now;
        }
        let mut said: Vec<(u8, Vec<u8>)> = Vec::new();
        take(&mut shell, line, &mut |what, bytes| said.push((what, bytes.to_vec())));
        for (what, bytes) in said {
            c.looks += (what == FRESH) as u32;
            c.stale += ([PAGE, WRITTEN].contains(&what) && !bytes.is_empty()) as u32;
            c.hand(what, &bytes);
        }
    }
    c.hand(DONE, b"");
}

/// The same, of a script that Rust may fall over in. It is played once to find out, and stops
/// short of that.
pub fn doubtful(c: &mut Corpus, label: &str, mut lines: Vec<Line>) {
    let mut shell = Shell::new();
    let sound = lines.iter().take_while(|line| {
        catch_unwind(AssertUnwindSafe(|| take(&mut shell, line, &mut |_, _| {}))).is_ok()
    }).count();
    if sound < lines.len() {
        c.fell += 1;
        lines.truncate(sound);
    }
    script(c, label, &lines);
}

const ALL: &str = "pwf";

fn journey(lines: &mut Vec<Line>, seed: u64, trace: Vec<Command>) {
    lines.extend([Begin(seed), Look(ALL)]);
    lines.extend(trace.into_iter().flat_map(|cmd| [Tell(cmd), Look(ALL)]));
}

/// One profile's runs of a matrix, one after another in the same `Session`. After every command
/// the page is looked at.
pub fn matrix(c: &mut Corpus, profile: usize, heeds: bool) {
    let mut lines = Vec::new();
    for seed in [42, 7, 1234] {
        let mut pilot = Pilot::new(seed, Profile::ALL[profile]);
        pilot.heeds = heeds;
        pilot.run().unwrap();
        journey(&mut lines, seed, pilot.trace);
        lines.extend([Ground, PutAway, Look(ALL)]);
    }
    script(c, if heeds { "the matrix, --heed, seen" } else { "the matrix, seen" }, &lines);
}

/// A trace that some other player left, from the title.
pub fn trace(c: &mut Corpus, seed: u64, raw: &str) {
    let mut lines = Vec::new();
    journey(&mut lines, seed, serde_json::from_str(raw).unwrap());
    script(c, "a journey, seen", &lines);
}

/// The recorded journey as `turns/budgets.py` counts it: a turn is a command and a look, and
/// before each look Rust says which kind it was, as `perf/playdate/scenes.mjs` has them.
pub fn console(c: &mut Corpus) {
    let recorded: Vec<Command> = serde_json::from_str(include_str!("../../../tests/journey.json")).unwrap();
    let mut lines = vec![Begin(42)];
    lines.extend(recorded.into_iter().flat_map(|cmd| [Tell(cmd), Look("")]));
    lines.extend([PutAway, Look(ALL)]);
    script(c, "the journey, counted", &lines);
}

fn kind(was: &Glance, now: &Glance, cmd: &Command) -> &'static str {
    match cmd {
        Command::NewRun { .. } => "a new journey",
        _ if was.map.id != now.map.id => "a crossing",
        Command::Move(_) if was.mode == "overworld" && now.mode == "overworld" => "a step",
        _ if was.battle.is_some() || now.battle.is_some() => "a battle",
        _ if was.dialogue.is_some() || now.dialogue.is_some() => "a conversation",
        _ => "the rest",
    }
}

/// What the console's build shows, held to Rust as the browser's is, though not after every
/// command: it runs in an emulator.
pub fn consoled(c: &mut Corpus) {
    let recorded: Vec<Command> = serde_json::from_str(include_str!("../../../tests/journey.json")).unwrap();
    let mut lines = vec![Begin(42)];
    for (n, cmd) in recorded.into_iter().enumerate() {
        lines.push(Tell(cmd));
        if n % 11 == 0 {
            lines.push(Look(if n % 121 == 0 { ALL } else { "w" }));
        }
    }
    script(c, "the journey, seen on the console", &lines);
    refused(c);
}

/// The recorded journey, looked at after every command, then every few, as a shell in a hurry
/// would. Then what no journey says: text that JSON has to spell another way.
pub fn walked(c: &mut Corpus) {
    let recorded: Vec<Command> = serde_json::from_str(include_str!("../../../tests/journey.json")).unwrap();
    let mut lines = Vec::new();
    journey(&mut lines, 42, recorded.clone());
    for (n, cmd) in recorded.into_iter().enumerate() {
        if n == 0 {
            lines.extend([Ashore(7), Look(ALL), Ground, Begin(42)]);
        }
        lines.push(Tell(cmd));
        if n % 7 == 0 {
            lines.push(Look("w"));
        }
        if n % 13 == 0 {
            lines.push(Look("p"));
        }
        if n % 401 == 0 {
            lines.extend([PutAway, Look(ALL)]);
        }
    }
    script(c, "the journey, seen", &lines);
    strange(c);
    accounts(c);
}

/// Accounts heard side by side, coalescing to `late` at four chimes, and leaving the page once
/// looked at. Driving `ask-bucket` through the seam also exercises `RunState.hear`'s count alone.
fn accounts(c: &mut Corpus) {
    use strata_core::state::{Chime, Decision, Heard};
    use strata_core::{folk, graph, world::World, Dir, Mode};

    let t = graph::graph().threads.iter().find(|t| t.id == "bucket").unwrap();
    let a = t.accounts.as_ref().unwrap();
    let ask_topic = |s: &strata_core::GameState, person: &str| -> usize {
        let d = folk::talk(s, person).unwrap();
        d.choices.iter().position(|ch| ch.next_id == format!("tell:{person}:ask-{}", t.id)).unwrap()
    };
    let stand_beside = |g: &mut Game, person: &str| -> Dir {
        let map_id = folk::home_of(person).unwrap();
        g.state.player.map_id = map_id.into();
        g.state.run.clock = Some(0);
        g.state.run.spoke = vec![person.into()];
        let map = World::shared().map(map_id);
        let npcs: Vec<_> = folk::people(&g.state, map).collect();
        let npc = npcs.iter().find(|p| p.id == person).unwrap();
        for (dx, dy, dir) in [(0, 1, Dir::Up), (0, -1, Dir::Down), (1, 0, Dir::Left), (-1, 0, Dir::Right)] {
            let (x, y) = (npc.x + dx, npc.y + dy);
            let tile = folk::tile(&g.state, map, x, y);
            if tile.is_walkable(&g.state.player) && !npcs.iter().any(|p| p.x == x && p.y == y) {
                g.state.player.x = x;
                g.state.player.y = y;
                g.state.player.facing = dir;
                return dir;
            }
        }
        panic!("no free tile beside {person}");
    };
    let ask = |g: &mut Game, lines: &mut Vec<Line>, person: &str| {
        let dir = stand_beside(g, person);
        let pick = ask_topic(&g.state, person);
        lines.extend([Open(g.to_save_json()), Look(ALL), Tell(Command::Interact(dir))]);
        g.step(Command::Interact(dir));
        assert_eq!(g.state.mode, Mode::Dialogue, "{person} did not answer");
        while g.state.dialogue.as_ref().is_some_and(|d| d.line_idx + 1 < d.lines.len()) {
            lines.push(Tell(Command::Confirm));
            g.step(Command::Confirm);
        }
        lines.extend([Tell(Command::Select(pick)), Look(ALL)]);
        g.step(Command::Select(pick));
    };

    let mut lines = Vec::new();
    let mut g = Game::ashore(42);
    let open = &t.open[0];
    g.state.run.decisions.push(Decision { hub: open.hub.clone(), node: open.node.clone(), choice: open.choice, unpicked: false });
    let heard_before = g.state.run.heard.len();
    ask(&mut g, &mut lines, &a.home);
    assert_eq!(g.state.run.heard.len(), heard_before + 1);
    assert!(g.state.run.heard.iter().any(|h| h.thread == t.id && h.telling == "home"));

    let abroad_map = folk::home_of(&a.abroad).unwrap();
    let abroad_who = folk::people(&g.state, World::shared().map(abroad_map)).find(|p| p.id == a.abroad)
        .and_then(|p| p.species_id).map(|id| strata_core::species_by_id(id).slug.to_string()).unwrap();
    g.state.run.heard.push(Heard {
        thread: t.id.clone(),
        telling: "away".into(),
        who: abroad_who,
        map: abroad_map.into(),
    });
    g.state.player.chimes.extend([Chime::Growth, Chime::Stone, Chime::Deep, Chime::Sky]);
    g.state.dialogue = None;
    g.state.mode = Mode::Overworld;
    ask(&mut g, &mut lines, &a.abroad);
    assert!(g.state.run.heard.iter().any(|h| h.thread == t.id && h.telling == "late"));

    let tie = &t.tie[0];
    g.state.run.decisions.push(Decision { hub: tie.hub.clone(), node: tie.node.clone(), choice: tie.choice, unpicked: false });
    g.state.dialogue = None;
    g.state.mode = Mode::Overworld;
    lines.extend([Open(g.to_save_json()), Look(ALL)]);
    script(c, "accounts, seen", &lines);
}

fn strange(c: &mut Corpus) {
    let mut lines = vec![Ashore(3), Look(ALL)];
    for (n, odd) in ["\u{7f}", "\u{7f}\u{7f}3", "\"", "\\", "\n\r\t\u{8}\u{c}\u{1}\u{1f}", "—😀é", "\u{2028}</script>", ""].iter().enumerate() {
        for s in crate::play::bases() {
            let mut v = serde_json::to_value(&s).unwrap();
            v["toast"] = json!(odd);
            v["ended_note"] = json!(format!("{odd}x{odd}"));
            v["flags"].as_array_mut().unwrap().push(json!(odd));
            if let Some(friend) = v["party"].get_mut(0) {
                friend["met_in"] = json!(odd);
            }
            if n % 2 == 0 {
                v["mode"] = json!("Dialogue");
                v["dialogue"] = json!({
                    "id": odd, "speaker": odd, "speaker_slug": odd, "lines": [odd, "b"], "line_idx": n / 4,
                    "choices": [{ "label": odd, "next_id": odd }], "choice_idx": 0, "after_event": null,
                });
            }
            lines.extend([Open(v.to_string()), Look(ALL), Ground]);
        }
    }
    doubtful(c, "strange words, seen", lines);
}

/// Puts one in so many of the cases that other parts ask into a script with others. The game that
/// is opened next takes the place of whatever was there.
pub fn wait(c: &mut Corpus, lines: impl FnOnce() -> Vec<Line>) {
    c.passed += 1;
    if c.passed % c.watching == 0 {
        c.waiting.extend(lines());
    }
    if c.waiting.len() > 1000 {
        flush(c);
    }
}

pub fn flush(c: &mut Corpus) {
    let lines = std::mem::take(&mut c.waiting);
    if !lines.is_empty() {
        doubtful(c, "a state, seen", lines);
    }
}

/// What a case of play.rs or fights.rs looked like to a shell: at its beginning, and after all
/// of its commands. The save goes in by the door, which puts some of them right.
pub fn shown(from: &str, took: &[Command]) -> Vec<Line> {
    let mut lines = vec![Open(from.into()), Look("pf"), Ground];
    lines.extend(took.iter().cloned().map(Tell));
    lines.extend([Look("p"), Look("w")]);
    lines
}

/// A game cannot be opened, and the shell goes on with the one it had.
pub fn refused(c: &mut Corpus) {
    let good = Game::ashore(5);
    let mut lines = vec![Begin(9), Look(ALL)];
    for (path, bad) in [
        ("/save_version", json!(99)), ("/player/map_id", json!("nowhere")), ("/player/level", json!(0)),
        ("/player/x", json!(-1)), ("/mode", json!("Battle")), ("/mode", json!("Dialogue")), ("/run/active", json!(["no", "where"])),
    ] {
        let mut v: Value = serde_json::to_value(&good.state).unwrap();
        *v.pointer_mut(path).unwrap() = bad;
        lines.extend([Open(v.to_string()), Look(ALL), Tell(Command::Confirm), Look(ALL), Open(good.to_save_json()), Look(ALL)]);
    }
    script(c, "a save refused, seen", &lines);
}
