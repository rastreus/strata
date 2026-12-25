//! What the people say, and where they stand. `folk.rs`, `roads.rs` and `doorstep.rs` keep these
//! to themselves, so they are cut from the source and not from the running game. Anything here
//! that no longer finds what it expects stops the cut.
use std::collections::BTreeSet;
use std::path::Path;

use strata_core::species_by_slug;

use crate::cut::{list, maybe, table, tall, text, NOTE};

const FOLK: &str = include_str!("../../../crates/strata-core/src/folk.rs");
const ROADS: &str = include_str!("../../../crates/strata-core/src/roads.rs");
const DOORSTEP: &str = include_str!("../../../crates/strata-core/src/doorstep.rs");
const RAISING: &str = include_str!("../../../crates/strata-core/src/raising.rs");
const STEP: &str = include_str!("../../../crates/strata-core/src/step.rs");
const BATTLE: &str = include_str!("../../../crates/strata-core/src/battle.rs");
const ENGINE: &str = include_str!("../../../crates/strata-core/src/graph/engine.rs");
const GRAPH: &str = include_str!("../../../crates/strata-core/src/graph/mod.rs");

/// A string literal: where it begins, where it ends, and what it says.
pub struct Quote {
    pub from: usize,
    pub end: usize,
    pub says: String,
}

/// Every string literal in `src`, which has no raw ones.
pub fn quotes(src: &str) -> Vec<Quote> {
    let mut out = Vec::new();
    let mut chars = src.char_indices().peekable();
    while let Some((from, c)) = chars.next() {
        if c == '/' && src[from..].starts_with("//") {
            while chars.next_if(|&(_, c)| c != '\n').is_some() {}
        }
        if c != '"' || src[..from].ends_with('\'') && src[from + 1..].starts_with('\'') {
            continue;
        }
        let mut says = String::new();
        loop {
            match chars.next().expect("a closing quote") {
                (i, '"') => break out.push(Quote { from, end: i + 1, says }),
                (_, '\\') => says.push(match chars.next().unwrap().1 {
                    c @ ('"' | '\\') => c,
                    'n' => '\n',
                    c => panic!("an escape nobody expected: {c}"),
                }),
                (_, c) => says.push(c),
            }
        }
    }
    out
}

/// From `head` to the brace or bracket alone on its line that ends it.
pub fn body(src: &'static str, head: &str) -> &'static str {
    let from = src.find(head).unwrap_or_else(|| panic!("no {head}"));
    let rest = &src[from..];
    let end = ["\n}", "\n]"].iter().filter_map(|e| rest.find(e)).min().unwrap();
    &rest[..end]
}

pub fn is_line(s: &str) -> bool {
    s.contains(' ')
}

/// The spoken lines of one function or list, in order.
pub fn spoken(src: &'static str, head: &str) -> Vec<String> {
    quotes(body(src, head)).into_iter().map(|q| q.says).filter(|s| is_line(s)).collect()
}

/// When a post is kept or a thing is being done, by how Rust says it.
fn when(said: &str) -> String {
    let said = said.trim_start_matches("|_, n| ").trim_start_matches("|s, _| ");
    if let Some(flag) = said.strip_prefix("s.has_flag(\"") {
        return format!(".Flag({})", text(flag.strip_suffix("\")").unwrap()));
    }
    if let Some(flag) = said.strip_prefix("!s.has_flag(\"") {
        return format!(".NoFlag({})", text(flag.strip_suffix("\")").unwrap()));
    }
    if let Some(day) = said.strip_prefix("n.day == ") {
        return format!(".Day({})", day.parse::<u32>().unwrap());
    }
    if let Some(day) = said.strip_prefix("n.day > ") {
        return format!(".Past({})", day.parse::<u32>().unwrap());
    }
    if let Some(hour) = said.strip_prefix("Hour::") {
        return format!(".At(.{hour})");
    }
    match said {
        "always" | "_" => ".Always",
        "morning_of" => ".MorningOf",
        "wedding" | "n.wedding()" => ".Wedding",
        "after" => ".After",
        "later" => ".Past(1)",
        "n.wed()" => ".Wed",
        "market" | "n.market()" => ".Market",
        "!n.market()" => ".NoMarket",
        "!n.market() && n.hour != Hour::Evening" => ".NoMarketDay",
        "!n.market() && n.hour == Hour::Evening" => ".NoMarketEvening",
        "contest" => ".Contest",
        "no_contest" => ".NoContest",
        "at_home" => ".AtHome",
        _ => panic!("no word for when: {said}"),
    }
    .into()
}

/// Rust's own words for the named times, so that a change to one is not missed.
const TIMES: [&str; 9] = [
    "fn morning_of(_: &GameState, n: Now) -> bool { n < Now { day: 1, hour: Hour::Noon } }",
    "fn wedding(_: &GameState, n: Now) -> bool { n.wedding() }",
    "fn after(_: &GameState, n: Now) -> bool { n == Now { day: 1, hour: Hour::Evening } }",
    "fn later(_: &GameState, n: Now) -> bool { n.day > 1 }",
    "fn market(_: &GameState, n: Now) -> bool { n.market() }",
    "fn contest(_: &GameState, n: Now) -> bool { n.contest() }",
    "fn no_contest(_: &GameState, n: Now) -> bool { !n.contest() }",
    "fn at_home(_: &GameState, n: Now) -> bool { n.day > 1 && !n.market() }",
    "fn always(_: &GameState, _: Now) -> bool { true }",
];

fn posts(head: &str) -> Vec<String> {
    body(FOLK, head).lines().filter_map(|l| l.trim().strip_prefix("post(")).map(|l| {
        let l = l.strip_suffix("),").unwrap();
        let q = quotes(l);
        let mut rest = l[q[2].end..].trim_start_matches(", ").splitn(3, ", ");
        let (x, y, at) = (rest.next().unwrap(), rest.next().unwrap(), rest.next().unwrap());
        let species = (!q[2].says.is_empty()).then(|| species_by_slug(&q[2].says).unwrap().id);
        format!(
            "Post {{ map: {}, id: {}, species_id: {}, x: {x}, y: {y}, when: {} }}",
            text(&q[0].says), text(&q[1].says), maybe(&species, u8::to_string), when(at)
        )
    }).collect()
}

/// Everyone who keeps a post, as often as they keep one, in the order of `POSTS`.
pub fn ids() -> Vec<String> {
    ["const TOWN", "const ABROAD", "const DOORSTEP"].iter().flat_map(|head| {
        body(FOLK, head).lines().filter_map(|l| l.trim().strip_prefix("post(")).map(|l| quotes(l)[1].says.clone())
    }).collect()
}

/// `(` is at the start of `src`. Where its `)` is.
pub fn closing(src: &str) -> usize {
    let quotes = quotes(src);
    let mut deep = 0;
    for (i, c) in src.char_indices() {
        if quotes.iter().any(|q| q.from <= i && i < q.end) {
            continue;
        }
        match c {
            '(' => deep += 1,
            ')' if deep == 1 => return i,
            ')' => deep -= 1,
            _ => {}
        }
    }
    panic!("it never closes")
}

/// Every `Said::of(id, lines)` in a function, with the `.ask` and `.then` after it. A speech
/// that says one thing or another has both, in the order they are written.
fn speeches(src: &'static str, head: &str) -> Vec<String> {
    let body = body(src, head);
    body.match_indices("Said::of(").map(|(at, call)| {
        let mut rest = &body[at + call.len() - 1..];
        let (mut id, mut lines, mut choices, mut after) = (String::new(), Vec::new(), Vec::new(), None);
        let mut name = "of";
        loop {
            let end = closing(rest);
            let args = &rest[..end];
            let mut said: Vec<String> = quotes(args).into_iter()
                .filter(|q| !args[..q.from].ends_with("has_flag(")).map(|q| q.says).collect();
            match name {
                "of" => {
                    if !is_line(&said[0]) {
                        id = said.remove(0).trim_end_matches("{}").into();
                    }
                    lines = said;
                }
                "and" => lines.extend(said),
                "ask" => choices = said.chunks(2).map(|c| {
                    format!("strata.state.DialogueChoice {{ label: {}, next_id: {} }}", text(&c[0]), text(&c[1]))
                }).collect(),
                "then" => after = said.pop(),
                "gossip" => {}
                _ => panic!("what is .{name}?"),
            }
            rest = &rest[end + 1..];
            let Some(next) = rest.strip_prefix('.') else { break };
            let open = next.find('(').unwrap();
            (name, rest) = (&next[..open], &next[open..]);
        }
        format!(
            "Said {{ id: {}, lines: {}, choices: {}, after: {} }}",
            text(&id), tall(&lines, 1, |l| text(l)), tall(&choices, 1, String::clone), maybe(&after, |a| text(a))
        )
    }).collect()
}

/// `(id, hour) if so => "line"`, tried in order.
fn doing() -> Vec<String> {
    body(FOLK, "pub fn doing(").lines().map(str::trim).filter(|l| l.starts_with("(\"")).map(|l| {
        let q = quotes(l);
        let line = q.last().unwrap();
        let head = l[..line.from].strip_suffix(" => ").unwrap();
        let (pattern, so) = head.split_once(" if ").unwrap_or((head, ""));
        let hour = pattern[q[0].end..].trim_start_matches(", ").trim_end_matches(')');
        assert!(so.is_empty() || hour == "_", "{l}");
        format!("Doing {{ id: {}, when: {}, line: {} }}", text(&q[0].says), when(if so.is_empty() { hour } else { so }), text(&line.says))
    }).collect()
}

/// `(country, id) => (line, more)`, tried in order. No id is anybody.
fn confidences() -> Vec<String> {
    let mut rows = Vec::new();
    let (mut names, mut lines) = (Vec::new(), Vec::new());
    for q in quotes(body(FOLK, "fn confidence(")) {
        (if is_line(&q.says) { &mut lines } else { &mut names }).push(q.says);
        if lines.len() == 2 {
            let who = names.get(1).cloned().unwrap_or_default();
            rows.push(format!(
                "Confidence {{ home: {}, id: {}, line: {}, more: {} }}",
                text(&names[0]), text(&who), text(&lines[0]), text(&lines[1])
            ));
            names.clear();
            lines.clear();
        }
    }
    assert!(names.is_empty() && lines.is_empty());
    rows
}

/// The flag of everything the traveller can be talked about for, and whoever stood in the way.
pub fn done() -> Vec<(String, Option<u8>)> {
    let all: Vec<String> = quotes(body(FOLK, "const DEEDS")).into_iter().map(|q| q.says).collect();
    all.chunks(7).map(|d| (d[0].clone(), species_by_slug(&d[2]).map(|s| s.id))).collect()
}

fn deeds() -> Vec<String> {
    let all: Vec<String> = quotes(body(FOLK, "const DEEDS")).into_iter().map(|q| q.says).collect();
    assert_eq!(all.len(), 7 * body(FOLK, "const DEEDS").matches("Deed { flag").count());
    all.chunks(7).map(|d| {
        let foe = (!d[2].is_empty()).then(|| species_by_slug(&d[2]).unwrap().id);
        format!(
            "Deed {{ flag: {}, map: {}, foe: {}, kind: [{}, {}], hard: [{}, {}] }}",
            text(&d[0]), text(&d[1]), maybe(&foe, u8::to_string), text(&d[3]), text(&d[4]), text(&d[5]), text(&d[6])
        )
    }).collect()
}

fn roads() -> Vec<String> {
    let body = body(ROADS, "const ROADS");
    body.split("Road { from: ").skip(1).map(|r| {
        let q = quotes(r);
        assert_eq!(q.len(), 4, "{r}");
        let gift = r[q[1].end..q[2].from].trim_start_matches(", gift: ").split(',').next().unwrap();
        format!(
            "Road {{ from: {}, to: {}, gift: .{gift}, line: {}, trace: {} }}",
            text(&q[0].says), text(&q[1].says), text(&q[2].says), text(&q[3].says)
        )
    }).collect()
}

/// Which map each conversation belongs to, from the arms of `hub_map`.
fn rooms() -> Vec<String> {
    let body = body(GRAPH, "pub fn hub_map(");
    let mut waiting = Vec::new();
    let mut rows = Vec::new();
    for q in quotes(body) {
        if body[..q.from].ends_with("=> ") {
            rows.extend(waiting.drain(..).map(|d: String| format!("Room {{ dialogue: {}, map: {} }}", text(&d), text(&q.says))));
        } else {
            waiting.push(q.says);
        }
    }
    assert!(waiting.is_empty());
    rows
}

fn words(out: &mut String, doc: &str, name: &str, lines: &[String]) {
    table(out, doc, name, "str", &lines.iter().map(|l| text(l)).collect::<Vec<_>>());
}

pub fn write() -> String {
    assert!(TIMES.iter().all(|t| FOLK.contains(t)), "a time of day has changed its meaning");
    let mut out = format!("{NOTE}namespace strata.folk\n");
    let books = [posts("const TOWN"), posts("const ABROAD"), posts("const DOORSTEP")];
    let mut at = 0;
    let rows = books.iter().map(|b| {
        at += b.len() as u64;
        [at - b.len() as u64, at]
    }).collect::<Vec<_>>();
    table(&mut out, "Everybody who keeps to an hour, and where: the village, then abroad, then the Doorstep.", "POSTS", "Post", &books.concat());
    table(&mut out, "Where each of those three begins and ends in `POSTS`.", "BOOKS", "[u64; 2]",
        &rows.iter().map(|r| list(r, u64::to_string)).collect::<Vec<_>>());
    words(&mut out, "What is heard as the hour turns.", "TURNINGS", &spoken(FOLK, "fn turning("));
    words(&mut out, "Who cried at the wedding.", "CRIED", &spoken(FOLK, "const CRIED"));
    words(&mut out, "What went wrong at it.", "WRONG", &spoken(FOLK, "const WRONG"));
    table(&mut out, "What the traveller did, as it is told two countries away.", "DEEDS", "Deed", &deeds());
    table(&mut out, "What the maps' own people are in the middle of. The first that fits.", "DOINGS", "Doing", &doing());
    table(&mut out, "What is told only to a friend. The first that fits, and no id is anybody.", "CONFIDENCES", "Confidence", &confidences());
    words(&mut out, "To somebody who has asked already.", "BRUSH", &spoken(FOLK, "fn again("));
    words(&mut out, "What is added when there is more to be asked.", "INVITES",
        &spoken(FOLK, "pub(crate) fn opening(").into_iter().filter(|l| l.starts_with(' ')).collect::<Vec<_>>());
    words(&mut out, "What is said back to an answer.", "ANSWERS",
        &spoken(FOLK, "pub fn answer(").into_iter().filter(|l| !l.starts_with("The ")).collect::<Vec<_>>());
    let said = [speeches(FOLK, "fn furniture("), speeches(FOLK, "fn said("), speeches(DOORSTEP, "pub(crate) fn talk(")].concat();
    table(&mut out, "Everything anybody opens with. Where it depends, both ways are here, in the order Rust has them.", "SPEECHES", "Said", &said);

    out.push_str("\nnamespace strata.roads\n");
    table(&mut out, "The roads that ask something of whoever leads.", "ROADS", "Road", &roads());

    out.push_str("\nnamespace strata.doorstep\n");
    words(&mut out, "What is being said as the traveller steps ashore.", "LANDING",
        &spoken(DOORSTEP, "pub fn land(").into_iter().filter(|l| l.contains('.')).collect::<Vec<_>>());

    out.push_str("\nnamespace strata.graph\n");
    table(&mut out, "The map each conversation belongs to.", "ROOMS", "Room", &rooms());
    crate::said::write(&mut out);
    out
}

/// A line with whatever is put into it left out. Rust writes `{x}` and Blood `$x` or `${x}`.
fn bare(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => while chars.next() != Some('}') {},
            '$' => {
                if chars.peek() != Some(&'{') {
                    while chars.next_if(|c| c.is_alphanumeric() || *c == '_').is_some() {}
                    out.push('_');
                }
                continue;
            }
            c => {
                out.push(c);
                continue;
            }
        }
        out.push('_');
    }
    out
}

/// Holds the Blood in `dir` to the Rust, line for line: everything said in one is said in the
/// other. It sees what no game has yet been made to say.
pub fn compare(dir: &Path) {
    let lines = |src: &str| quotes(src).into_iter().map(|q| bare(&q.says)).filter(|l| is_line(l)).collect::<BTreeSet<_>>();
    let mut rust = lines(FOLK);
    rust.extend(lines(ROADS.split("#[test]").next().unwrap()));
    for src in [crate::said::DIALOGUE, DOORSTEP, RAISING, STEP, ENGINE] {
        rust.extend(lines(src.split("#[cfg(test)]").next().unwrap()));
    }
    // How a battle begins and is settled, and what is said to a creature that will say no more.
    // Whatever else is said during one is not ported yet.
    rust.extend(lines(BATTLE.split("if action == BattleAction::Speak {").nth(1).unwrap().split("return Some(Cue::Cancel)").next().unwrap()));
    for head in [
        "pub fn begin_battle(", "fn colour_battle(", "fn finish_battle_befriend(", "pub fn settle_befriend(", "pub fn settle_part(",
        "pub fn gain_xp(", "fn grant_xp_and_loot(", "pub fn close_finished_battle(",
    ] {
        rust.extend(lines(body(BATTLE, head)));
    }
    let mut blood = BTreeSet::new();
    for file in ["prose", "folk", "talk", "roads", "doorstep", "dialogue", "raising", "step", "engine", "choosing", "battle"] {
        blood.extend(lines(&std::fs::read_to_string(dir.join(file).with_extension("blood")).unwrap()));
    }
    let mut apart: BTreeSet<_> = rust.symmetric_difference(&blood).map(String::as_str).collect();
    // What nobody says, what was looked for in an old save, and what the two put together out
    // of different pieces. The games of the corpus hear those last ones whole.
    for known in [
        "the last ending is unconditional", "validated graph target", "Owl Feather",
        " _", "_ _", "_ grows to Lv. _. ", "_ grows to Lv. _. _.",
    ] {
        assert!(apart.remove(known), "no longer apart: {known}");
    }
    assert!(apart.is_empty(), "said in one and not in the other: {apart:#?}");
    println!("{{\"lines_said_alike\":{}}}", rust.len());
}
