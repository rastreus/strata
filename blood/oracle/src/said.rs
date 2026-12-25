//! What the four roads' own people open with, what is said back to an answer, and which battle
//! each story begins. `dialogue.rs` has all of it inside its functions, so it is cut from the
//! source as the rest of what is said is, in prose.rs.
use strata_core::species_by_slug;

use crate::cut::{maybe, table, tall, text};
use crate::prose::{body, closing, is_line, quotes, spoken};

pub const DIALOGUE: &str = include_str!("../../../crates/strata-core/src/dialogue.rs");
const DOORSTEP: &str = include_str!("../../../crates/strata-core/src/doorstep.rs");

/// The arguments between the brackets of a call, or the items of a list.
fn parts(src: &str) -> Vec<&str> {
    let quotes = quotes(src);
    let (mut deep, mut from, mut out) = (0, 0, Vec::new());
    for (i, c) in src.char_indices() {
        if quotes.iter().any(|q| q.from <= i && i < q.end) {
            continue;
        }
        match c {
            '(' | '[' | '{' => deep += 1,
            ')' | ']' | '}' => deep -= 1,
            ',' if deep == 0 => {
                out.push(src[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    out.push(src[from..].trim());
    out.retain(|p| !p.is_empty());
    out
}

/// One string, by itself or in a `Some`.
fn only(src: &str) -> Option<String> {
    let mut all = quotes(src);
    assert!(all.len() < 2, "{src}");
    all.pop().map(|q| q.says)
}

/// The source of a function with every line it knows by name written out.
fn written_out(head: &str) -> String {
    let mut src = body(DIALOGUE, head).to_string();
    let mut named = 0;
    for line in DIALOGUE.lines().filter(|l| l.starts_with("const ") && l.contains(": &str = ")) {
        let (name, says) = line["const ".len()..].split_once(": &str = ").unwrap();
        src = src.replace(name, says.trim_end_matches(';'));
        named += 1;
    }
    assert_eq!(named, 3, "a line with a name has come or gone");
    src
}

/// Every conversation a function can open. A line that depends on something is there each way,
/// in the order they are written, and so is one worked out just before the call.
fn talks(head: &str, calls: &[&str]) -> Vec<String> {
    let src = written_out(head);
    let mut at: Vec<(usize, usize)> = calls.iter()
        .flat_map(|c| src.match_indices(c).map(|(i, c)| (i, i + c.len() - 1)).collect::<Vec<_>>()).collect();
    at.sort_unstable();
    let mut done = 0;
    at.into_iter().filter_map(|(from, open)| {
        let end = open + closing(&src[open..]);
        let args = parts(&src[open + 1..end]);
        if from < done || args[0].starts_with('$') {
            return None;
        }
        assert_eq!(args.len(), 6, "{args:?}");
        let before = quotes(&src[done..from]).into_iter().filter(|q| is_line(&q.says));
        // "Rested." has no space in it, and no flag has a stop.
        let lines: Vec<String> = before.chain(quotes(args[3]).into_iter().filter(|q| is_line(&q.says) || q.says.ends_with('.')))
            .map(|q| q.says).collect();
        done = end;
        let pairs = quotes(args[4]);
        assert_eq!(pairs.len() % 2, 0);
        let choices: Vec<String> = pairs.chunks(2).map(|c| choice(&c[0].says, &c[1].says)).collect();
        Some(talk(&only(args[0]).unwrap(), &only(args[1]).unwrap(), only(args[2]), &lines, &choices, only(args[5])))
    }).collect()
}

fn choice(label: &str, next: &str) -> String {
    format!("strata.state.DialogueChoice {{ label: {}, next_id: {} }}", text(label), text(next))
}

fn talk(id: &str, speaker: &str, slug: Option<String>, lines: &[String], choices: &[String], after: Option<String>) -> String {
    format!(
        "Talk {{ id: {}, speaker: {}, speaker_slug: {}, lines: {}, choices: {}, after: {} }}",
        text(id), text(speaker), maybe(&slug, |s| text(s)), tall(lines, 1, |l| text(l)), tall(choices, 1, String::clone), maybe(&after, |a| text(a))
    )
}

/// The crossing, with what somebody who has finished before may ask for.
fn crossing() -> String {
    let begin = body(DOORSTEP, "pub fn begin(");
    let open = begin.find("make_dialogue(").unwrap() + "make_dialogue".len();
    let args = parts(&begin[open + 1..open + closing(&begin[open..])]);
    assert_eq!((args.len(), args[3], args[5]), (6, "CROSSING.to_vec()", "None"));
    let said = quotes(&begin[..open]);
    let pairs: Vec<_> = said.iter().filter(|q| is_line(&q.says) || q.says.starts_with("door:")).collect();
    assert_eq!(pairs.len(), 4);
    let choices: Vec<String> = pairs.chunks(2).map(|c| choice(&c[0].says, &c[1].says)).collect();
    talk(&only(args[0]).unwrap(), &only(args[1]).unwrap(), only(args[2]), &spoken(DOORSTEP, "const CROSSING"), &choices, None)
}

/// `"start_…_battle" => … species … (sp.id, level, true, tag)`, and the tag's way back to it.
fn fights() -> Vec<String> {
    let after = body(DIALOGUE, "pub fn apply_after_action(");
    let tags: Vec<String> = quotes(body(DIALOGUE, "pub fn battle_action_for(")).into_iter().map(|q| q.says).collect();
    let all = quotes(after);
    let rows: Vec<String> = all.iter().enumerate().filter(|(_, q)| q.says.ends_with("_battle")).map(|(i, q)| {
        let (slug, tag) = (&all[i + 1], &all[i + 2]);
        let how = after[slug.end..tag.from].split("Some((sp.id, ").nth(1).unwrap();
        let (level, boss) = how.trim_end_matches(", ").split_once(", ").unwrap();
        assert_eq!(boss, "true");
        assert!(tags.chunks(2).any(|t| t[0] == tag.says && t[1] == q.says), "{} is not how {} begins", q.says, tag.says);
        format!(
            "Fight {{ action: {}, species: {}, level: {}, boss: true, tag: {} }}",
            text(&q.says), species_by_slug(&slug.says).unwrap().id, level.parse::<u32>().unwrap(), text(&tag.says)
        )
    }).collect();
    assert_eq!(rows.len() * 2, tags.len());
    rows
}

pub fn write(out: &mut String) {
    out.push_str("\nnamespace strata.dialogue\n");
    let rows = [
        vec![crossing()],
        talks("fn build_npc_dialogue(", &["opening!(", "make_dialogue("]),
        talks("pub fn resolve_choice(", &["make_dialogue("]),
    ].concat();
    let ids: std::collections::BTreeSet<&str> = rows.iter().map(|r| r.split(", speaker").next().unwrap()).collect();
    assert_eq!(ids.len(), rows.len(), "two conversations have one name");
    table(out, "Everything the story's own people say. Where it depends, both ways are here, in the order Rust has them.", "TALKS", "Talk", &rows);
    let next = spoken(DIALOGUE, "fn next_exchange(");
    table(out, "Where the parcel in hand goes next, the last of the errands first.", "ERRANDS", "str", &next.iter().map(|l| text(l)).collect::<Vec<_>>());
    table(out, "The story's battles, and what begins each.", "FIGHTS", "Fight", &fights());
}

/// Everything a conversation can end in, by name.
pub fn actions() -> Vec<String> {
    let src = body(DIALOGUE, "pub fn apply_after_action(");
    quotes(src).into_iter().filter(|q| src[q.end..].starts_with(" =>")).map(|q| q.says).collect()
}

/// Every answer of the story's own.
pub fn replies() -> Vec<String> {
    let src = body(DIALOGUE, "pub fn resolve_choice(");
    quotes(src).into_iter().filter(|q| src[q.end..].starts_with(" =>") || src[q.end..].starts_with(" | \"")).map(|q| q.says).collect()
}

/// Every flag that anything anybody says may hang on.
pub fn flags() -> Vec<String> {
    let all: std::collections::BTreeSet<String> = [DIALOGUE, DOORSTEP].iter()
        .flat_map(|src| quotes(src).into_iter().filter(|q| src[..q.from].ends_with("_flag(") || src[..q.from].ends_with("met(")).map(|q| q.says).collect::<Vec<_>>())
        .collect();
    all.into_iter().collect()
}
