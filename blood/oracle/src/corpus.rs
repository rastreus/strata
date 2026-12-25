//! Every case of the gate, each with what Rust says to it, for `blood/gate.mjs` to read as it
//! comes. There are gigabytes of them, so they go down a pipe and never to a disk. The parts
//! stand alone and can be run side by side.
//!
//! A case is a label, a kind, a seed, some input, and one or two answers. All numbers are
//! little-endian and every run of bytes has its length before it.
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufWriter, Stdout, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

use serde_json::{json, Value};
use strata_core::distinctive::reason;
use strata_core::pilot::{Pilot, Profile};
use strata_core::raising::LESSONS;
use strata_core::rng::Rng;
use strata_core::species::{species_by_id, species_by_slug, SpeciesDef, GALLERY_ONLY, STRATA};
use strata_core::{
    graph::seed::MAP_REVISION, Ability, Chime, Command, Dir, Distinctive, Game, GameState, ItemKind, KeyItem,
    StoryBeat, World, ALL_SPECIES,
};

use crate::{asked, fights, play, ties, watch};

const SAVE: u8 = 0;
const NEW: u8 = 1;
const DICE: u8 = 2;
const MOVES: u8 = 3;
const CAST: u8 = 4;
const WORDS: u8 = 5;
const END: u8 = 6;
pub const GRAPH: u8 = 7;
pub const DECISIONS: u8 = 8;
pub const MAP: u8 = 9;
pub const MAPS: u8 = 10;
pub const DEAL: u8 = 11;
pub const TIES: u8 = 12;
pub const SIGHT: u8 = 13;
pub const ACT: u8 = 14;
pub const PLAY: u8 = 15;
pub const WATCH: u8 = 16;

/// In place of a length: the answer is the input, byte for byte.
const SAME: u32 = u32::MAX;

pub struct Corpus {
    out: BufWriter<Stdout>,
    tally: BTreeMap<String, u32>,
    /// What the Rust itself falls over on: a sum too large, or a line of a map cut short.
    /// There is nothing to match.
    pub fell: u32,
    /// Openings followed to a tie, a seed to each.
    pub tied: u32,
    /// Commands taken, and which of them were turns of a battle, by what was done. Every line that
    /// stood in a battle's log.
    pub steps: u32,
    pub turns: u32,
    pub fought: BTreeMap<String, u32>,
    pub logs: BTreeSet<String>,
    /// Events told, by kind, and how battles ended.
    pub events: BTreeMap<String, u32>,
    /// Answers of the graph that were given, by node and place. Conditions that could not be
    /// brought about, and conditions of two halves met by one.
    pub answered: BTreeSet<(usize, usize)>,
    pub unmet: u32,
    pub halves: u32,
    /// Views shown. The cases of play.rs and fights.rs are only looked at if this says so, and
    /// then one in so many, a hundred to a script.
    pub looks: u32,
    /// Views that Rust itself kept too long: what it has not noticed, Blood need not.
    pub stale: u32,
    pub watching: usize,
    pub waiting: Vec<watch::Line>,
    pub passed: usize,
}

impl Corpus {
    fn new() -> Self {
        Self {
            out: BufWriter::with_capacity(1 << 20, std::io::stdout()), tally: BTreeMap::new(), fell: 0, tied: 0, steps: 0, turns: 0,
            fought: BTreeMap::new(), logs: BTreeSet::new(), events: BTreeMap::new(), answered: BTreeSet::new(), unmet: 0, halves: 0,
            looks: 0, stale: 0, watching: 0, waiting: Vec::new(), passed: 0,
        }
    }

    fn bytes(&mut self, b: &[u8]) {
        self.out.write_all(&(b.len() as u32).to_le_bytes()).unwrap();
        self.out.write_all(b).unwrap();
    }

    pub fn case(&mut self, label: &str, kind: u8, seed: u64, input: &[u8], answers: &[Result<Vec<u8>, String>]) {
        if self.watching > 0 && ![WATCH, END].contains(&kind) {
            // Other parts ask this. Here a state is only a page to look at.
            if kind == SIGHT {
                watch::wait(self, || vec![watch::Line::Open(String::from_utf8(input.to_vec()).unwrap()), watch::Line::Look("p")]);
            }
            return;
        }
        *self.tally.entry(label.to_string()).or_default() += 1;
        self.bytes(label.as_bytes());
        self.out.write_all(&[kind]).unwrap();
        self.out.write_all(&seed.to_le_bytes()).unwrap();
        self.bytes(input);
        self.out.write_all(&[answers.len() as u8]).unwrap();
        for a in answers {
            self.out.write_all(&[a.is_ok() as u8]).unwrap();
            match a {
                Ok(b) if b == input => self.out.write_all(&SAME.to_le_bytes()).unwrap(),
                Ok(b) => self.bytes(b),
                Err(why) => self.bytes(why.as_bytes()),
            }
        }
    }

    /// Something a script handed over, after the case that has the script.
    pub fn hand(&mut self, what: u8, said: &[u8]) {
        self.out.write_all(&[what]).unwrap();
        self.bytes(said);
    }

    /// One save, asked for twice: as it was written, and as the game opens it.
    fn save(&mut self, label: &str, raw: &str) {
        let asked = catch_unwind(AssertUnwindSafe(|| {
            let copy = serde_json::from_str::<GameState>(raw)
                .map(|s| serde_json::to_string(&s).unwrap().into_bytes())
                .map_err(|e| e.to_string());
            let open = Game::from_save_json(raw).map(|g| g.to_save_json().into_bytes());
            [copy, open]
        }));
        match asked {
            Ok(answers) => self.case(label, SAVE, 0, raw.as_bytes(), &answers),
            Err(_) => self.fell += 1,
        }
    }
}

fn value(g: &Game) -> Value {
    serde_json::to_value(&g.state).unwrap()
}

fn without(object: &mut Value, keys: &[&str]) {
    if let Some(o) = object.as_object_mut() {
        for k in keys {
            o.remove(*k);
        }
    }
}

type Age = (&'static str, fn(&mut Value));

/// What saves looked like before each thing was kept, made by taking it out again.
const AGES: [Age; 10] = [
    ("before versions", |v| without(v, &["save_version"])),
    ("before heard", |v| without(&mut v["run"], &["heard"])),
    ("before familiar", |v| without(&mut v["run"], &["familiar"])),
    ("before roads", before_roads),
    ("before folk", |v| without(&mut v["run"], &["clock", "planks", "spoke", "standing"])),
    ("before map revisions", |v| {
        without(&mut v["run"], &["map_revision"]);
        if let Some(m) = v["run"]["marks"].get_mut(0) {
            m["x"] = 0.into();
        }
    }),
    ("before every mark", |v| {
        if let Some(marks) = v["run"]["marks"].as_array_mut() {
            marks.pop();
        }
    }),
    ("before lessons", before_lessons),
    ("before the graph", |v| without(v, &["run"])),
    ("before all of it", |v| {
        before_roads(v);
        before_lessons(v);
        without(v, &["save_version", "run"]);
        if v["battle"].is_object() {
            without(&mut v["battle"], &["spoken", "told"]);
        }
    }),
];

fn companions(v: &mut Value, keys: &[&str]) {
    for who in ["party", "sanctuary"] {
        for c in v[who].as_array_mut().unwrap() {
            without(c, keys);
        }
    }
}

fn before_roads(v: &mut Value) {
    without(&mut v["run"], &["walked", "act_told"]);
    companions(v, &["roads"]);
}

fn before_lessons(v: &mut Value) {
    without(v, &["rested", "lesson_due"]);
    companions(v, &["lessons", "roads"]);
}

fn ages(c: &mut Corpus, from: &Value) {
    for (label, age) in AGES {
        let mut v = from.clone();
        age(&mut v);
        c.save(label, &v.to_string());
    }
}

pub const PARTS: [&str; 53] = [
    "runs", "matrix", "heed", "spoiled0", "spoiled1", "spoiled2", "graph", "days0", "days1", "ties0", "ties1", "ties2", "ties3",
    "journey", "played0", "played1", "played2", "played3", "answers0", "answers1", "ground0", "ground1", "people", "wander0", "wander1",
    "fights0", "fights1",
    "seen0", "seen1", "seen2", "seen3", "seen4", "seen5", "heeded0", "heeded1", "heeded2", "heeded3", "heeded4", "heeded5", "walked",
    "looks-days0", "looks-days1", "looks-answers0", "looks-answers1", "looks-ground0", "looks-ground1", "looks-people", "looks-fights0",
    "looks-fights1", "looks-wander0", "looks-wander1", "console", "consoled",
];

/// One part. What `looks-` comes before is only looked at.
pub fn write(part: &str) {
    let mut c = Corpus::new();
    std::panic::set_hook(Box::new(|_| {}));
    let part = part.strip_prefix("looks-").inspect(|_| c.watching = 1).unwrap_or(part);
    match part {
        "walked" => {
            watch::walked(&mut c);
            watch::refused(&mut c);
        }
        "console" => watch::console(&mut c),
        "consoled" => watch::consoled(&mut c),
        _ if part.starts_with("seen") => watch::matrix(&mut c, part[4..].parse().unwrap(), false),
        _ if part.starts_with("heeded") => watch::matrix(&mut c, part[6..].parse().unwrap(), true),
        "runs" => {
            tables(&mut c);
            new_runs(&mut c);
            phase1(&mut c);
            journey(&mut c);
            maps(&mut c);
        }
        "matrix" => matrix(&mut c, false),
        "heed" => matrix(&mut c, true),
        "graph" => {
            // First, while the core has read no files and can be held to a console's heap.
            asked::deals(&mut c);
            asked::rare(&mut c);
            asked::graphs(&mut c);
            asked::maps(&mut c);
        }
        "days0" | "days1" => asked::days(&mut c, part[4..].parse().unwrap()),
        "journey" => play::journey(&mut c),
        "played0" | "played1" | "played2" | "played3" => play::matrix(&mut c, part[6..].parse().unwrap()),
        "answers0" | "answers1" => play::answers(&mut c, part[7..].parse().unwrap()),
        "ground0" | "ground1" => play::ground(&mut c, part[6..].parse().unwrap()),
        "people" => play::people(&mut c),
        "fights0" | "fights1" => fights::all(&mut c, part[6..].parse().unwrap()),
        "wander0" | "wander1" => play::wander(&mut c, part[6..].parse().unwrap()),
        "ties0" | "ties1" | "ties2" | "ties3" => ties::follow(&mut c, part[4..].parse().unwrap()),
        _ => {
            // Only the scenes are wanted here, and "runs" has the rest.
            let mut unheard = Corpus::new();
            let scenes = scenes(&mut unheard, false);
            let third: usize = part[7..].parse().unwrap();
            if third == 0 {
                old_words(&mut c, &scenes);
                spelling(&mut c, &scenes[0]);
            }
            scenes.iter().skip(third).step_by(3).for_each(|s| spoil(&mut c, s));
        }
    }
    finish(c);
}

/// A journey that another player took, from a file of its commands.
pub fn trace(file: &str) {
    let mut c = Corpus::new();
    watch::trace(&mut c, 42, &std::fs::read_to_string(file).unwrap());
    finish(c);
}

/// The last of it: a case of no kind, that says how many there should have been.
fn finish(mut c: Corpus) {
    watch::flush(&mut c);
    let told = json!({ "fell": c.fell, "tied": c.tied, "of": c.tally, "looks": c.looks, "stale": c.stale, "play": play::told(&c) }).to_string();
    c.case("", END, 0, told.as_bytes(), &[]);
    c.out.flush().unwrap();
}

/// The one save in the repository that an older game really wrote.
fn phase1(c: &mut Corpus) {
    let raw = include_str!("../../../crates/strata-core/tests/fixtures/phase1.json");
    c.save("phase1.json", raw);
    let mut old: Value = serde_json::from_str(raw).unwrap();
    ages(c, &old);
    old["run"]["heard"] = json!([{"thread": "bucket", "telling": "home", "who": "oniscus-basalt", "map": "shallows"}]);
    c.save("phase1.json", &old.to_string());
}

/// The whole recorded journey, saved after every command.
fn journey(c: &mut Corpus) {
    scenes(c, true);
}

/// Plays the journey and gives back one save of each kind of scene in it.
fn scenes(c: &mut Corpus, keep: bool) -> Vec<Value> {
    let trace: Vec<Command> = serde_json::from_str(include_str!("../../../tests/journey.json")).unwrap();
    let mut g = Game::new(42);
    let mut scenes: BTreeMap<(String, bool, bool, bool), Value> = BTreeMap::new();
    if keep {
        c.save("journey", &g.to_save_json());
    }
    for (i, cmd) in trace.into_iter().enumerate() {
        g.step(cmd);
        let s = &g.state;
        let kind = (format!("{:?}", s.mode), s.dialogue.is_some(), s.run.active.is_some(), s.battle.is_some());
        // The last of each kind has the most in it.
        scenes.insert(kind, value(&g));
        if keep {
            c.save("journey", &g.to_save_json());
            if i % 61 == 0 {
                ages(c, &value(&g));
            }
            if i % 13 == 0 {
                asked::about(c, "seen on the journey", &g.state, i);
            }
        }
    }
    scenes.into_values().collect()
}

/// The eighteen runs of `strata-cli --matrix 42 7 1234`, with `--heed` or without: how each
/// ended, and how it stood along the way.
fn matrix(c: &mut Corpus, heeds: bool) {
    for profile in Profile::ALL {
        for seed in [42, 7, 1234] {
            let mut pilot = Pilot::new(seed, profile);
            pilot.heeds = heeds;
            pilot.run().unwrap();
            c.save(if heeds { "matrix finals, --heed" } else { "matrix finals" }, &pilot.game.to_save_json());
            ages(c, &value(&pilot.game));
            let mut g = Game::new(seed);
            for (i, cmd) in pilot.trace.into_iter().enumerate() {
                g.step(cmd);
                if i % 40 == 0 {
                    c.save("matrix, along the way", &g.to_save_json());
                }
                if i % 397 == 0 {
                    ages(c, &value(&g));
                }
                if i % 83 == 0 {
                    asked::about(c, "seen along the way", &g.state, i);
                }
            }
            assert_eq!(g.to_save_json(), pilot.game.to_save_json());
        }
    }
}

/// Everywhere a traveller could be said to stand, on the old maps and the new.
fn maps(c: &mut Corpus) {
    let mut plain = value(&Game::ashore(42));
    // Bare of marks, which are the bulk of a save and are laid again.
    plain["run"]["marks"] = json!([]);
    let mut able = plain.clone();
    able["player"]["abilities"] = json!(["VineStep", "ResonantTap", "LanternLure", "AetherStep"]);
    able["player"]["key_items"] = json!(["HematiteKey"]);
    for m in World::shared().maps.values() {
        for (n, (x, y)) in (-1..=m.width).flat_map(|x| (-1..=m.height).map(move |y| (x, y))).enumerate() {
            let mut v = if n % 2 == 0 { plain.clone() } else { able.clone() };
            v["player"]["map_id"] = m.id.clone().into();
            v["player"]["x"] = x.into();
            v["player"]["y"] = y.into();
            v["run"]["planks"] = (n % 6).into();
            if n % 5 == 0 {
                without(&mut v["run"], &["map_revision"]);
            }
            c.save("standing anywhere", &v.to_string());
        }
    }
    for planks in 0..=5 {
        for x in 27..=32 {
            let mut v = plain.clone();
            v["player"]["x"] = x.into();
            v["player"]["y"] = 15.into();
            v["run"]["planks"] = planks.into();
            c.save("standing anywhere", &v.to_string());
        }
    }
}

/// Conversations whose words changed after they were published, and the retired lesson.
fn old_words(c: &mut Corpus, scenes: &[Value]) {
    let talk = scenes.iter().find(|s| s["mode"] == "Dialogue" && s["run"]["active"].is_null()).unwrap();
    for id in ["strix_quest", "roundel_call", "mentor_first", "field_lesson", "cottage_desk"] {
        for battle in scenes.iter().map(|s| &s["battle"]).filter(|b| b.is_object()).chain([&Value::Null]) {
            let mut v = talk.clone();
            v["dialogue"]["id"] = id.into();
            v["dialogue"]["lines"] = json!(["An Owl Feather, for Mola Strata.", "Mola Strata.", "Owl Feather", "—", ""]);
            v["battle"] = battle.clone();
            c.save("words since changed", &v.to_string());
        }
    }
}

/// Fields a save counts in `usize`. The browser's is 32 bits and so is a console's; this Rust's
/// is not, so it is not asked about numbers in between.
const WORDS_WIDE: [&str; 5] = ["menu_tab", "menu_cursor", "line_idx", "choice_idx", "choice"];

/// One save with each thing in it spoiled in turn. Most are refused, and the point is that
/// both refuse the same ones, for the same reason.
fn spoil(c: &mut Corpus, scene: &Value) {
    // Two marks stand for the forty, which would be most of every case. Opening lays them again.
    let mut scene = scene.clone();
    scene["run"]["marks"].as_array_mut().unwrap().truncate(2);
    let scene = &scene;
    let mut paths = Vec::new();
    walk(scene, String::new(), &mut paths);
    let numbers = [
        json!(-2147483649i64), json!(-2147483648i64), json!(-1), json!(0), json!(1), json!(3), json!(63), json!(64),
        json!(100), json!(101), json!(255), json!(256), json!(2147483647u32), json!(2147483648u32),
        json!(4294967295u32), json!(4294967296u64), json!(u64::MAX), json!(1.5), json!(1e30), json!(-0.0),
    ];
    let words = [
        "", "x", "Up", "Calm", "Battle", "Dialogue", "Overworld", "Victory", "Sonus", "Sky", "Tidestone", "Parted",
        "grown", "cottage", "shallows", "unknown", "graph:", "graph:0", "graph:+0", "graph:01", "graph:7", "graph:-1",
        "graph:x", "graph:keep", "graph:99999999999999999999", "field_lesson", "\u{0}\u{1f}\u{7f}\"\\/\n\t—😀",
    ];
    for path in &paths {
        let name = path.rsplit('/').next().unwrap();
        let mut gone = scene.clone();
        let (parent, _) = path.rsplit_once('/').unwrap();
        match gone.pointer_mut(parent).unwrap() {
            Value::Object(o) => drop(o.remove(name)),
            Value::Array(a) => drop(a.remove(name.parse().unwrap())),
            _ => unreachable!(),
        }
        c.save("spoiled", &gone.to_string());
        // Everything of its own kind, and one or two of every other.
        let mut others = vec![
            Value::Null, json!(true), json!(false), json!(5), json!("x"), json!([]), json!({}), json!([1]), json!(["Sonus"]),
        ];
        match scene.pointer(path).unwrap() {
            Value::Number(_) => others.extend(numbers.iter().cloned()),
            Value::String(_) => others.extend(words.iter().map(|w| json!(w))),
            _ => {}
        }
        for new in others {
            if WORDS_WIDE.contains(&name) && new.as_u64().is_some_and(|n| n > u32::MAX as u64) {
                continue;
            }
            // serde would read a record from a list of its fields, and these two would do with
            // the lists here. No game ever wrote one, and Blood takes none.
            if ["/run", "/rng"].contains(&path.as_str()) && new.is_array() {
                continue;
            }
            let mut v = scene.clone();
            *v.pointer_mut(path).unwrap() = new;
            c.save("spoiled", &v.to_string());
        }
    }
    // Two spoiled at once is where the order of the checks shows.
    let hard = [
        ("/save_version", json!(2)), ("/player/map_id", json!("unknown")), ("/player/x", json!(-1)),
        ("/player/level", json!(0)), ("/mode", json!("Battle")), ("/mode", json!("Dialogue")),
        ("/mode", json!("Title")), ("/run/active", json!(["no", "where"])), ("/run/active", json!(["pier_letter", "start"])),
        ("/run/strays", json!({"grown": [1, 64]})), ("/run/strays", json!({"sky": [63], "deep": []})),
        ("/dialogue", Value::Null), ("/battle", Value::Null),
    ];
    for (i, (a, x)) in hard.iter().enumerate() {
        for (b, y) in &hard[i..] {
            let mut v = scene.clone();
            *v.pointer_mut(a).unwrap() = x.clone();
            *v.pointer_mut(b).unwrap() = y.clone();
            c.save("spoiled twice", &v.to_string());
        }
    }
}

/// The address of everything in a save. Two of a list stand for the rest.
fn walk(v: &Value, at: String, out: &mut Vec<String>) {
    if !at.is_empty() {
        out.push(at.clone());
    }
    match v {
        Value::Object(o) => o.iter().for_each(|(k, v)| walk(v, format!("{at}/{k}"), out)),
        Value::Array(a) => a.iter().take(2).enumerate().for_each(|(i, v)| walk(v, format!("{at}/{i}"), out)),
        _ => {}
    }
}

/// The same save in other spellings, and things that are nearly JSON.
fn spelling(c: &mut Corpus, scene: &Value) {
    let mut small = scene.clone();
    without(&mut small, &["run"]);
    small["flags"] = json!(["b", "a", "c", "a", "é", "z", "Z"]);
    small["toast"] = "Tide—\"Village\"\\ \n\t\u{1}\u{7f}😀".into();
    let plain = small.to_string();
    c.save("spelling", &serde_json::to_string_pretty(&small).unwrap());
    c.save("spelling", &format!(" \r\n\t{plain} \n"));
    for end in 0..plain.len() {
        if plain.is_char_boundary(end) {
            c.save("cut short", &plain[..end]);
        }
    }
    for junk in ["}", ",", "x", "null", "\u{0}", "\u{feff}"] {
        c.save("spelling", &format!("{plain}{junk}"));
        c.save("spelling", &format!("{junk}{plain}"));
    }
    // Everything in quotes said the long way.
    let mut long = String::new();
    let mut inside = false;
    let mut chars = plain.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                inside = !inside;
                long.push(ch);
            }
            '\\' => {
                long.push(ch);
                let next = chars.next().unwrap();
                long.push(next);
            }
            _ if inside => ch.encode_utf16(&mut [0; 2]).iter().for_each(|u| long.push_str(&format!("\\u{u:04X}"))),
            _ => long.push(ch),
        }
    }
    c.save("spelling", &long);
    // A value for a field nobody knows, for one that is text, and for one that is a number.
    let values = [
        "0", "-0", "00", "01", "-", "-1", "+1", "1.", "1.0", ".5", "1e", "1e5", "1E+5", "1e-", "1.5e3", "1x", "0x1",
        "99999999999999999999999999", "1e999", "true", "tru", "truex", "True", "null", "nul", "NaN", "",
        "\"\"", "\"a", "\"\\\"", "\"\\/\\b\\f\\n\\r\\t\\\\\\\"\"", "\"\\x\"", "\"\\u12\"", "\"\\u12G4\"", "\"\\u00e9\\u00E9\"",
        "\"\\ud83d\\ude00\"", "\"\\ud83d\"", "\"\\ud83dx\"", "\"\\ud83d\\n\"", "\"\\ud83d\\ud83d\"", "\"\\ude00\"",
        "\"\\ud7ff\\ue000\\uffff\"", "\"\\u0000\"", "\"\\u07ff\\u0800\"", "\"\n\"", "\"\t\"", "\"\u{7f}\"", "'a'",
        "[]", "[ ]", "[1]", "[1,]", "[,1]", "[1 2]", "[1,2", "[[[[]]]]", "[[]", "[}", "{}", "{ }", "{\"a\":1}",
        "{\"a\":1,}", "{\"a\" 1}", "{\"a\":}", "{a:1}", "{\"a\":1 \"b\":2}", "{\"a\":[{\"b\":[{}]}],\"c\":{}}", "{\"a\":[}]",
        "{\"\\ud83d\":1}", "{\"\\x\":1}", "{1:1}", "[true,false,null,\"\",-1.5e+3]", "[\"\\ud83d\"]",
    ];
    let bare = plain.strip_prefix('{').unwrap();
    for v in values {
        c.save("spelling", &format!("{{\"zz\":{v},{bare}"));
        c.save("spelling", &format!("{{\"zz\":{v},\"zz\":{v},{bare}"));
    }
    for field in ["toast", "menu_tab", "turn", "rested", "seed"] {
        let mut v = small.clone();
        without(&mut v, &[field]);
        let bare = v.to_string();
        let bare = bare.strip_prefix('{').unwrap().to_string();
        for x in values {
            c.save("spelling", &format!("{{\"{field}\":{x},{bare}"));
        }
        c.save("spelling", &format!("{{\"{field}\":null,\"{field}\":null,{bare}"));
    }
    for (field, value) in [("menu_tab", "1"), ("run", "{}"), ("mode", "\"Title\""), ("toast", "null")] {
        c.save("spelling", &format!("{{\"{field}\":{value},{bare}"));
    }
    // Keys that are numbers, in and out of order, and twice.
    let entry = "{\"seen\":true,\"befriended\":false,\"defeated\":true}";
    let other = "{\"seen\":false,\"befriended\":true,\"defeated\":false}";
    without(&mut small, &["bestiary"]);
    let bare = small.to_string();
    let bare = bare.strip_prefix('{').unwrap();
    for keys in [
        vec!["0"], vec!["255", "9", "10", "0"], vec!["256"], vec!["-1"], vec!["-0"], vec!["01"], vec!["1.0"], vec![" 1"],
        vec!["1 "], vec![""], vec!["x"], vec!["\\u0031"], vec!["7", "3", "7"], vec!["300000000000000000000"], vec!["1e1"],
    ] {
        let rows: Vec<String> = keys.iter().enumerate()
            .map(|(i, k)| format!("\"{k}\":{}", if i % 2 == 0 { entry } else { other })).collect();
        c.save("spelling", &format!("{{\"bestiary\":{{{}}},{bare}", rows.join(",")));
    }
    let deep = format!("{}1{}", "[".repeat(5000), "]".repeat(5000));
    c.save("spelling", &format!("{{\"zz\":{deep},{bare}"));
    for whole in ["", " ", "{", "{}", "[]", "null", "1", "\"\"", "{\"save_version\":1}"] {
        c.save("spelling", whole);
    }
}

fn new_runs(c: &mut Corpus) {
    for seed in (0..200).chain([1234, u32::MAX as u64, 1 << 53, u64::MAX]) {
        c.case("new runs", NEW, seed, b"", &[Ok(Game::new(seed).to_save_json().into_bytes())]);
    }
    for seed in (0..64).chain([1234, u64::MAX]) {
        let mut rng = Rng::new(seed);
        let draws: Vec<u8> = (0..2048u32).map(|n| match n % 4 {
            0 => rng.next_u64(),
            1 => rng.range(n % 7, n % 40) as u64,
            2 => rng.chance(n % 104) as u64,
            _ => {
                let all: Vec<u64> = (0..(n % 9) as u64).collect();
                rng.pick(&all).copied().unwrap_or(u64::MAX)
            }
        }).flat_map(u64::to_le_bytes).collect();
        c.case("dice", DICE, seed, b"", &[Ok(draws)]);
        moves(c, seed);
    }
}

/// As `gate.moves`, on the state's own methods.
fn moves(c: &mut Corpus, seed: u64) {
    let mut dice = Rng::new(!seed);
    let list: Vec<u8> = (0..400).map(|_| dice.next_u64() as u8).collect();
    let mut g = Game::new(seed);
    let s = &mut g.state;
    // The gate's moves are made before any marks are laid.
    *s = GameState::new(seed);
    let keys = [
        KeyItem::FieldGlass, KeyItem::GlimmerSpore, KeyItem::FlintSpark, KeyItem::AmberBead, KeyItem::WovenOarCloth,
        KeyItem::OpalPenny, KeyItem::HematiteKey, KeyItem::StrataCharm, KeyItem::OwlFeather, KeyItem::WakingChord,
    ];
    let mut told = 0;
    for pair in list.chunks(2) {
        let n = pair[1] as usize;
        let (item, key) = (ItemKind::ALL[n % 4], keys[n % 10]);
        match pair[0] % 12 {
            0 => s.advance_beat(StoryBeat::ALL[n % 12]),
            1 => s.set_flag(&format!("flag{n}")),
            2 => s.add_key(key),
            3 => s.remove_key(key),
            4 => s.add_item(item, n as u32 % 5),
            5 => told += s.take_item(item) as u32,
            6 => s.mark_seen(pair[1]),
            7 => s.mark_befriended(pair[1]),
            8 => s.mark_defeated(pair[1]),
            9 => s.heal_all(),
            10 => s.player.hp -= 1,
            _ => {
                if s.has_flag(&format!("flag{n}")) || s.has_key(key) {
                    told += s.item_count(item) + 1;
                }
            }
        }
    }
    s.turn = (s.befriend_count() * 1000 + s.seen_count()) as u64;
    s.step_counter = told;
    s.player.xp = s.player.xp_for_next_level();
    s.player.pebbles = (s.player.atk() * 100 + s.player.def()) as u32;
    c.case("moves", MOVES, seed, &list, &[Ok(g.to_save_json().into_bytes())]);
}

fn put_species(out: &mut String, s: &SpeciesDef) {
    let [first, then] = s.preferred_acts;
    for line in [
        format!("{} {} {} {} {}", s.id, s.slug, s.svg_file, s.stratum, STRATA[s.stratum as usize]),
        s.name.into(),
        format!("{} {} {first:?} {then:?}", s.temperament.name(), s.distinctive.name()),
        format!("{} {} {} {:?}", s.base_hp, s.base_atk, s.base_def, s.skill_kind),
        s.skill_name.into(), s.field_note.into(), s.description.into(), s.inspect_hint.into(),
        s.attack_line.into(), s.happy_line.into(), s.befriend_line.into(),
    ] {
        out.push_str(&line);
        out.push('\n');
    }
}

/// The tables and the words, spelled as `gate.cast` and `gate.words` spell them.
fn tables(c: &mut Corpus) {
    let mut out = String::new();
    ALL_SPECIES.iter().chain(GALLERY_ONLY).for_each(|s| put_species(&mut out, s));
    for (i, s) in ALL_SPECIES.iter().enumerate() {
        out += &format!("{} {}\n", species_by_slug(s.slug).unwrap().id, species_by_id(i as u8).id);
    }
    out += &format!("{} {}\n", species_by_slug("nobody").is_none(), species_by_id(200).id);
    for a in Distinctive::ALL {
        out += &format!("{} {} {}\n", a.name(), a.english(), a.gloss());
        for b in Distinctive::ALL {
            let f = a.against(b);
            out += &format!("{} {} {} {} {}\n", f.key(), f.quarters(), f.of(37), f.of(-7), reason(a, b).unwrap_or(""));
        }
    }
    c.case("species and distinctives", CAST, 0, b"", &[Ok(out.into_bytes())]);

    let mut out = String::new();
    for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
        out += &format!("{} {} {}\n", d.as_str(), d.delta().0, d.delta().1);
    }
    for b in StoryBeat::ALL {
        out += &format!("{} {} {} {}\n{}\n{}\n", b.index(), b.act_number(), b.act(), b.label(), b.question(), b.summary());
    }
    for a in [Ability::VineStep, Ability::ResonantTap, Ability::LanternLure, Ability::AetherStep] {
        out += &format!("{} {}\n", a.name(), a.desc());
    }
    for c in [Chime::Growth, Chime::Stone, Chime::Deep, Chime::Sky] {
        out += &format!("{}\n", c.name());
    }
    for i in ItemKind::ALL {
        out += &format!("{} {}\n", i.name(), i.desc());
    }
    for k in [
        KeyItem::FieldGlass, KeyItem::GlimmerSpore, KeyItem::FlintSpark, KeyItem::AmberBead, KeyItem::WovenOarCloth,
        KeyItem::OpalPenny, KeyItem::HematiteKey, KeyItem::StrataCharm, KeyItem::OwlFeather, KeyItem::WakingChord,
    ] {
        out += &format!("{} {}\n", k.name(), k.desc());
    }
    out += &format!("{MAP_REVISION} {LESSONS}\n");
    c.case("words", WORDS, 0, b"", &[Ok(out.into_bytes())]);
}
