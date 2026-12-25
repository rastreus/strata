//! Tables for Blood. `cast.blood` is every species row. `country.blood` is as much of the maps
//! and the graph as opening a save asks about, until phase 18 ports both and retires it.
use std::fmt::Write;
use std::path::Path;

use strata_core::graph::{graph, seed::mark_ground, Anchor, Answer};
use strata_core::species::{SpeciesDef, GALLERY_ONLY};
use strata_core::{World, ALL_SPECIES};

const NOTE: &str = "// Cut from crates/strata-core by blood/oracle. Never edit it: run `sh gate.sh cut`.\n";

pub fn write(dir: &Path) {
    std::fs::write(dir.join("cast.blood"), cast()).unwrap();
    std::fs::write(dir.join("country.blood"), country()).unwrap();
}

/// A Blood text literal. `$` begins an interpolation there.
fn text(s: &str) -> String {
    assert!(!s.chars().any(char::is_control), "{s:?}");
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "$$"))
}

fn table(out: &mut String, doc: &str, name: &str, kind: &str, rows: &[String]) {
    lines(out, doc, name, kind, rows.len(), rows);
}

/// As `table`, for lines that hold several values each.
fn lines(out: &mut String, doc: &str, name: &str, kind: &str, len: usize, rows: &[String]) {
    write!(out, "\n/// {doc}\npub const {name}: [{kind}; {len}] = [\n").unwrap();
    for row in rows {
        writeln!(out, "    {row},").unwrap();
    }
    out.push_str("]\n");
}

fn species(s: &SpeciesDef) -> String {
    let mut out = String::from("Species {\n");
    let mut field = |name: &str, value: String| writeln!(out, "        {name}: {value}").unwrap();
    field("id", s.id.to_string());
    field("slug", text(s.slug));
    field("name", text(s.name));
    field("svg_file", text(s.svg_file));
    field("stratum", s.stratum.to_string());
    field("temperament", format!(".{:?}", s.temperament));
    field("distinctive", format!(".{:?}", s.distinctive));
    field("preferred_acts", format!("[.{:?}, .{:?}]", s.preferred_acts[0], s.preferred_acts[1]));
    field("base_hp", s.base_hp.to_string());
    field("base_atk", s.base_atk.to_string());
    field("base_def", s.base_def.to_string());
    field("skill_name", text(s.skill_name));
    field("skill_kind", format!(".{:?}", s.skill_kind));
    field("field_note", text(s.field_note));
    field("description", text(s.description));
    field("inspect_hint", text(s.inspect_hint));
    field("attack_line", text(s.attack_line));
    field("happy_line", text(s.happy_line));
    field("befriend_line", text(s.befriend_line));
    out.push_str("    }");
    out
}

fn cast() -> String {
    let mut out = format!("{NOTE}namespace strata.species\n");
    let rows = |all: &[SpeciesDef]| all.iter().map(species).collect::<Vec<_>>();
    table(&mut out, "The cast of the game.", "ALL_SPECIES", "Species", &rows(ALL_SPECIES));
    table(&mut out, "Pieces no map, rule or save knows of.", "GALLERY_ONLY", "Species", &rows(GALLERY_ONLY));
    out
}

fn country() -> String {
    let (world, graph) = (World::shared(), graph());
    let mut ground: Vec<u32> = Vec::new();
    // In the order Rust plants them, which is by id.
    let maps: Vec<String> = world.maps.values().map(|m| {
        let at = ground.len();
        ground.resize(at + (m.width * m.height + 31) as usize / 32, 0);
        for (x, y) in mark_ground(m) {
            let bit = (x * m.height + y) as usize;
            ground[at + bit / 32] |= 1 << (bit % 32);
        }
        let tiles: String = m.tiles.iter().map(|t| t.to_char()).collect();
        format!(
            "Land {{ id: {}, interior: {}, width: {}, height: {}, spawn_x: {}, spawn_y: {}, ground: {at}, tiles: {} }}",
            text(&m.id), m.interior, m.width, m.height, m.spawn_x, m.spawn_y, text(&tiles)
        )
    }).collect();

    let mut nodes = Vec::new();
    let hubs: Vec<String> = graph.hubs.iter().map(|h| {
        let at = nodes.len();
        nodes.extend(h.nodes.iter().map(|n| format!("Node {{ id: {}, choices: {} }}", text(&n.id), n.choices.len())));
        let map = match &h.anchor {
            Anchor::Mark { map } => map.as_str(),
            _ => "",
        };
        format!(
            "Hub {{ id: {}, map: {}, optional: {}, nodes: {at}, end: {} }}",
            text(&h.id), text(map), h.optional, nodes.len()
        )
    }).collect();

    let mut answers = Vec::new();
    let mut say = |all: &[Answer]| {
        answers.extend(all.iter().map(|a| {
            let hub = graph.hubs.iter().position(|h| h.id == a.hub).unwrap();
            format!("Answer {{ hub: {hub}, node: {}, choice: {} }}", text(&a.node), a.choice)
        }));
        answers.len()
    };
    let threads: Vec<String> = graph.threads.iter().map(|t| {
        let (open, tie, end) = (say(&[]), say(&t.open), say(&t.tie));
        format!("Thread {{ id: {}, open: {open}, tie: {tie}, end: {end} }}", text(&t.id))
    }).collect();

    let words: Vec<String> = ground.chunks(8)
        .map(|row| row.iter().map(|w| w.to_string()).collect::<Vec<_>>().join(", ")).collect();
    let mut out = format!("{NOTE}namespace strata.country\n");
    table(&mut out, "Every map, by id. `ground` is where its bits begin in `GROUND`.", "LANDS", "Land", &maps);
    lines(&mut out, "Where a mark may lie: a bit to a tile, column by column.", "GROUND", "u32", ground.len(), &words);
    table(&mut out, "Every hub in the order of the graph. `map` is empty unless it is a mark.", "HUBS", "Hub", &hubs);
    table(&mut out, "The nodes of each hub, and how many answers each has.", "NODES", "Node", &nodes);
    table(&mut out, "Each thread's opening answers, then those that tie it.", "THREADS", "Thread", &threads);
    table(&mut out, "The answers the threads name.", "ANSWERS", "Answer", &answers);
    out
}
