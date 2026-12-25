//! Tables for Blood, so that nothing is typed out twice. `cast.blood` is every species row,
//! `maps.blood` the twelve maps, `decisions.blood` the whole graph, and `prose.blood` what
//! `folk.rs`, `roads.rs` and `doorstep.rs` keep to themselves.
use std::fmt::Write;
use std::path::Path;

use strata_core::graph::{graph, seed::mark_ground, Anchor, Answer, Choice, Cond, Effect, Ending, Hub, Node, Target, Term, Thread};
use strata_core::species::{SpeciesDef, GALLERY_ONLY};
use strata_core::world::MapDef;
use strata_core::{World, ALL_SPECIES};

pub const NOTE: &str = "// Cut from crates/strata-core by blood/oracle. Never edit it: run `sh gate.sh cut`.\n";

pub fn write(dir: &Path) {
    std::fs::write(dir.join("cast.blood"), cast()).unwrap();
    std::fs::write(dir.join("maps.blood"), maps()).unwrap();
    std::fs::write(dir.join("decisions.blood"), decisions()).unwrap();
    std::fs::write(dir.join("prose.blood"), crate::prose::write()).unwrap();
}

/// A Blood text literal. `$` begins an interpolation there.
pub fn text(s: &str) -> String {
    assert!(!s.chars().any(char::is_control), "{s:?}");
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "$$"))
}

pub fn table(out: &mut String, doc: &str, name: &str, kind: &str, rows: &[String]) {
    write!(out, "
/// {doc}
pub const {name}: [{kind}; {}] = [
", rows.len()).unwrap();
    for row in rows {
        writeln!(out, "    {row},").unwrap();
    }
    out.push_str("]
");
}

/// A list on one line.
pub fn list<T>(all: &[T], one: impl Fn(&T) -> String) -> String {
    format!("[{}]", all.iter().map(one).collect::<Vec<_>>().join(", "))
}

/// A list with a line to each, `deep` steps in.
pub fn tall<T>(all: &[T], deep: usize, one: impl Fn(&T) -> String) -> String {
    if all.is_empty() {
        return "[]".into();
    }
    let step = "    ".repeat(deep);
    let rows: String = all.iter().map(|x| format!("{step}    {},
", one(x))).collect();
    format!("[
{rows}{step}]")
}

pub fn maybe<T>(x: &Option<T>, one: impl Fn(&T) -> String) -> String {
    x.as_ref().map_or(".None".into(), |x| format!(".Some({})", one(x)))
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

fn ground(m: &MapDef) -> Vec<u32> {
    let mut bits = vec![0u32; (m.width * m.height + 31) as usize / 32];
    for (x, y) in mark_ground(m) {
        let bit = (x * m.height + y) as usize;
        bits[bit / 32] |= 1 << (bit % 32);
    }
    bits
}

fn map(m: &MapDef) -> String {
    let rows: Vec<String> = m.tiles.chunks(m.width as usize).map(|r| r.iter().map(|t| t.to_char()).collect()).collect();
    let mut out = String::from("Map {\n");
    let mut field = |name: &str, value: String| writeln!(out, "        {name}: {value}").unwrap();
    field("id", text(&m.id));
    field("name", text(&m.name));
    field("region_name", text(&m.region));
    field("interior", m.interior.to_string());
    field("wild_pool", list(&m.wild_pool, u8::to_string));
    field("wild_rate", m.wild_rate.to_string());
    field("spawn_x", m.spawn_x.to_string());
    field("spawn_y", m.spawn_y.to_string());
    field("width", m.width.to_string());
    field("height", m.height.to_string());
    field("tiles", tall(&rows, 2, |r| text(r)));
    field("portals", tall(&m.portals, 2, |p| format!(
        "Portal {{ x: {}, y: {}, target_map: {}, target_x: {}, target_y: {}, req_flag: {} }}",
        p.x, p.y, text(&p.target_map), p.target_x, p.target_y, maybe(&p.req_flag, |f| text(f))
    )));
    field("npcs", tall(&m.npcs, 2, |n| format!("Npc {{ x: {}, y: {}, id: {}, species_id: {} }}", n.x, n.y, text(&n.id), n.species_id)));
    field("chests", tall(&m.chests, 2, |c| format!(
        "Chest {{ x: {}, y: {}, id: {}, item_spec: {}, qty: {} }}", c.x, c.y, text(&c.id), text(&c.item_spec), c.qty
    )));
    field("signs", tall(&m.signs, 2, |s| format!("Sign {{ x: {}, y: {}, text: {} }}", s.x, s.y, text(&s.text))));
    field("traces", tall(&m.traces, 2, |t| format!(
        "Trace {{ x: {}, y: {}, id: {}, name: {}, board_x: {}, board_y: {} }}", t.x, t.y, text(&t.id), text(&t.name), t.board.0, t.board.1
    )));
    out.push_str("    }");
    out
}

fn maps() -> String {
    let all: Vec<&MapDef> = World::shared().maps.values().collect();
    let mut out = format!("{NOTE}namespace strata.world\n");
    table(&mut out, "Every map, by id.", "MAPS", "Map", &all.iter().map(|m| map(m)).collect::<Vec<_>>());
    let ground: Vec<String> = all.iter().map(|m| list(&ground(m), u32::to_string)).collect();
    table(&mut out, "What `mark_ground` finds on each: a bit to a tile, column by column.", "GROUND", "Vec<u32>", &ground);
    out
}

fn term(t: &Term) -> String {
    match t {
        Term::Flag(f) => format!(".Flag({})", text(f)),
        Term::Story(f) => format!(".Story({})", text(f)),
        Term::Tally(l, n) => format!(".Tally {{ lean: .{l:?}, n: {n} }}"),
        Term::Leaning(l) => format!(".Leaning(.{l:?})"),
        Term::Item(i, n) => format!(".Item {{ item: .{i:?}, n: {n} }}"),
        Term::Lead(d) => format!(".Lead(.{d:?})"),
        Term::Road(d) => format!(".Road(.{d:?})"),
        Term::Hour(h) => format!(".Hour(.{h:?})"),
        // The rest hold one number, or nothing.
        t => format!(".{t:?}"),
    }
}

fn cond(c: &Cond) -> String {
    list(&c.clauses, |any| list(any, |l| {
        format!("Literal {{ negated: {}, at_most: {}, term: {} }}", l.negated, l.at_most, term(&l.term))
    }))
}

fn effect(e: &Effect) -> String {
    match e {
        Effect::Tally(l, n) => format!(".Tally {{ lean: .{l:?}, n: {n} }}"),
        Effect::Item(i, n) => format!(".Item {{ item: .{i:?}, n: {n} }}"),
        Effect::Standing(map, n) => format!(".Standing {{ map: {}, n: {n} }}", text(map)),
        Effect::Stray(map, id) => format!(".Stray {{ map: {}, species: {id} }}", text(map)),
        Effect::Omen(tag, kind, n) => format!(".Omen {{ tag: {}, kind: .{kind:?}, n: {n} }}", text(tag)),
        Effect::Spar(id, level) => format!(".Spar {{ species: {id}, level: {level} }}"),
        Effect::Flag(f) => format!(".Flag({})", text(f)),
        Effect::Win(tag) => format!(".Win({})", text(tag)),
        Effect::Fight(tag) => format!(".Fight({})", text(tag)),
        Effect::Shut(hub) => format!(".Shut({})", text(hub)),
        e => format!(".{e:?}"),
    }
}

fn target(t: &Target) -> String {
    match t {
        Target::Node(n) => format!(".Node({})", text(n)),
        Target::Roll(of) => format!(".Roll({})", list(of, |n| text(n))),
        Target::Read(a) => format!(".Read(.{a:?})"),
        t => format!(".{t:?}"),
    }
}

fn choice(c: &Choice) -> String {
    format!(
        "Choice {{ label: {}, cond: {}, target: {}, effects: {} }}",
        text(&c.label), cond(&c.cond), target(&c.target), list(&c.effects, effect)
    )
}

fn node(n: &Node) -> String {
    format!(
        "Node {{ id: {}, who: {}, lines: {}, asides: {}, choices: {} }}",
        text(&n.id), maybe(&n.who, u8::to_string), tall(&n.lines, 2, |l| text(l)),
        tall(&n.asides, 2, |(when, line)| format!("Aside {{ when: {}, line: {} }}", cond(when), text(line))),
        tall(&n.choices, 2, choice)
    )
}

fn hub(h: &Hub) -> String {
    let anchor = match &h.anchor {
        Anchor::Mark { map } => format!(".Mark({})", text(map)),
        Anchor::Graft { dialogue, keep } => format!(".Graft {{ dialogue: {}, keep: {} }}", text(dialogue), text(keep)),
        Anchor::Creature(id) => format!(".Creature({id})"),
        Anchor::Talk { person, ask } => format!(".Talk {{ person: {}, ask: {} }}", text(person), text(ask)),
    };
    format!(
        "Hub {{ id: {}, title: {}, who: {}, anchor: {anchor}, optional: {}, when: {}, nodes: {} }}",
        text(&h.id), text(&h.title), maybe(&h.who, u8::to_string), h.optional, cond(&h.when), tall(&h.nodes, 1, node)
    )
}

/// The save's address of an answer, as rows of the graph.
fn answer(a: &Answer) -> String {
    let hub = graph().hubs.iter().position(|h| h.id == a.hub).unwrap();
    let node = graph().hubs[hub].nodes.iter().position(|n| n.id == a.node).unwrap();
    format!("Answer {{ hub: {hub}, node: {node}, choice: {} }}", a.choice)
}

fn thread(t: &Thread) -> String {
    let mut out = String::from("Thread {\n");
    let mut field = |name: &str, value: String| writeln!(out, "        {name}: {value}").unwrap();
    field("id", text(&t.id));
    field("question", text(&t.question));
    field("open", list(&t.open, answer));
    field("turn", list(&t.turn, answer));
    field("tie", list(&t.tie, answer));
    field("kept", text(&t.kept));
    field("say", text(&t.say));
    field("reply", text(&t.reply));
    field("local", text(&t.local));
    field("away", text(&t.away));
    field("accounts", maybe(&t.accounts, |a| format!(
        "Accounts {{ asked: {}, home: {}, abroad: {}, late: {} }}", text(&a.asked), text(&a.home), text(&a.abroad), text(&a.late)
    )));
    field("parts", tall(&t.parts, 2, |p| format!("Part {{ nature: .{:?}, answer: {}, line: {} }}", p.nature, answer(&p.answer), text(&p.line))));
    field("differ", list(&t.differ, |d| text(d)));
    out.push_str("    }");
    out
}

fn ending(e: &Ending) -> String {
    let mut out = String::from("Ending {\n");
    let mut field = |name: &str, value: String| writeln!(out, "        {name}: {value}").unwrap();
    field("id", text(&e.id));
    field("title", text(&e.title));
    field("when", cond(&e.when));
    field("hum", text(&e.hum));
    field("homecoming", tall(&e.homecoming, 2, |l| text(l)));
    field("close", tall(&e.close, 2, |l| text(l)));
    field("takes", text(&e.takes));
    field("echo", text(&e.echo));
    out.push_str("    }");
    out
}

fn decisions() -> String {
    let g = graph();
    let mut out = format!("{NOTE}// The whole graph, as `strata.parse` reads it from the `.graph` files.\nnamespace strata.graph\n");
    let mut rows = |doc, name, kind, rows: Vec<String>| table(&mut out, doc, name, kind, &rows);
    rows("Every decision.", "HUBS", "Hub", g.hubs.iter().map(hub).collect());
    rows("Every question a journey can open.", "THREADS", "Thread", g.threads.iter().map(thread).collect());
    rows("Threads that belong together.", "GATHERS", "Gather", g.gathers.iter().map(|x| {
        format!("Gather {{ id: {}, line: {}, threads: {} }}", text(&x.id), text(&x.line), list(&x.threads, |t| text(t)))
    }).collect());
    rows("The endings, in the order they are tried.", "ENDINGS", "Ending", g.endings.iter().map(ending).collect());
    rows("What gives a creature's appetite away.", "TELLS", "Tell", g.tells.iter().map(|(want, line)| {
        format!("Tell {{ want: {}, line: {} }}", text(want), text(line))
    }).collect());
    let optional: Vec<String> = World::shared().maps.keys().map(|map| {
        let rows: Vec<usize> = g.hubs.iter().enumerate()
            .filter(|(_, h)| h.optional && matches!(&h.anchor, Anchor::Mark { map: m } if m == map)).map(|(i, _)| i).collect();
        list(&rows, usize::to_string)
    }).collect();
    table(&mut out, "The optional marks of each map of `strata.world.MAPS`, by row.", "OPTIONAL", "Vec<u64>", &optional);
    // As `supply` in engine.rs has it: nine story battles are won or befriended, and nothing is zero.
    let mut supply = [9, 9, 0, 0, 0];
    for e in g.hubs.iter().flat_map(|h| &h.nodes).flat_map(|n| &n.choices).flat_map(|c| &c.effects) {
        if let Effect::Tally(l, by) = e {
            supply[*l as usize] += by;
        }
    }
    let supply = list(&supply, |n: &u32| n.max(&1).to_string());
    writeln!(out, "\n/// How much of each lean the whole graph has to give.\npub const SUPPLY: [u64; 5] = {supply}").unwrap();
    out
}
