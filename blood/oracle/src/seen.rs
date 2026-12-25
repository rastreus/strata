//! What Rust says to the questions of `gate/dump.blood`, `gate/sight.blood` and
//! `gate/acts.blood`, line for line as they spell it.
use std::collections::BTreeSet;
use std::fmt::Write;
use std::sync::OnceLock;

use strata_core::distinctive::Distinctive;
use strata_core::folk;
use strata_core::graph::seed::{appetite, mark_ground, present, roll, tell, visitor};
use strata_core::graph::{
    self, graph, Anchor, Answer, Appetite, Choice, Cond, Effect, Ending, Graph, Hub, Lean, OmenKind, Target, Term,
    Thread, ThreadStatus,
};
use strata_core::raising;
use strata_core::state::DialogueState;
use strata_core::world::MapDef;
use strata_core::{build_view, view, Ability, Cue, GameState, KeyItem, TileKind, World, ALL_SPECIES};

use crate::{dialogue, roads};

macro_rules! line {
    ($out:expr, $($what:tt)*) => { writeln!($out, $($what)*).unwrap() };
}

pub fn or<T: ToString>(x: Option<T>) -> String {
    x.map_or("-".into(), |x| x.to_string())
}

// ---------- The graph ----------

fn term(t: &Term) -> String {
    match t {
        Term::Flag(f) => format!("flag:{f}"),
        Term::Story(f) => format!("story:{f}"),
        Term::Tally(l, n) => format!("tally:{}:{n}", l.key()),
        Term::Leaning(l) => format!("leaning:{}", l.key()),
        Term::Chimes(n) => format!("chimes:{n}"),
        Term::Party(n) => format!("party:{n}"),
        Term::With(id) => format!("with:{id}"),
        Term::Friend(id) => format!("friend:{id}"),
        Term::Item(i, n) => format!("item:{}:{n}", i.name()),
        Term::Pebbles(n) => format!("pebbles:{n}"),
        Term::Kith(n) => format!("kith:{n}"),
        Term::Fights(n) => format!("fights:{n}"),
        Term::Lead(d) => format!("lead:{}", d.name()),
        Term::Road(d) => format!("road:{}", d.name()),
        Term::Hour(h) => format!("hour:{}", *h as u8),
        Term::Market => "market".into(),
    }
}

fn cond(c: &Cond) -> String {
    let mut out = String::new();
    for clause in &c.clauses {
        out.push('&');
        for l in clause {
            out += if l.negated { "|!" } else { "|" };
            out.push(if l.at_most { '<' } else { '>' });
            out += &term(&l.term);
        }
    }
    out
}

fn effect(e: &Effect) -> String {
    match e {
        Effect::Tally(l, n) => format!("tally:{}:{n}", l.key()),
        Effect::Flag(f) => format!("flag:{f}"),
        Effect::Item(i, n) => format!("item:{}:{n}", i.name()),
        Effect::Pebbles(n) => format!("pebbles:{n}"),
        Effect::Standing(map, n) => format!("standing:{map}:{n}"),
        Effect::Bond(n) => format!("bond:{n}"),
        Effect::Hp(n) => format!("hp:{n}"),
        Effect::Heal => "heal".into(),
        Effect::Xp(n) => format!("xp:{n}"),
        Effect::Join(id) => format!("join:{id}"),
        Effect::JoinFoe => "joinfoe".into(),
        Effect::PartFoe => "partfoe".into(),
        Effect::Kith => "kith".into(),
        Effect::Trust(n) => format!("trust:{n}"),
        Effect::Ire(n) => format!("ire:{n}"),
        Effect::Hurt(n) => format!("hurt:{n}"),
        Effect::Stray(map, id) => format!("stray:{map}:{id}"),
        Effect::Omen(tag, kind, n) => {
            let kind = match kind {
                OmenKind::Trust => "trust",
                OmenKind::Hp => "hp",
                OmenKind::Atk => "atk",
            };
            format!("omen:{tag}:{kind}:{n}")
        }
        Effect::Win(tag) => format!("win:{tag}"),
        Effect::Fight(tag) => format!("fight:{tag}"),
        Effect::Spar(id, level) => format!("spar:{id}:{level}"),
        Effect::Shut(hub) => format!("shut:{hub}"),
        Effect::Unpick => "unpick".into(),
    }
}

fn target(t: &Target) -> String {
    match t {
        Target::Node(n) => format!("node:{n}"),
        Target::Roll(of) => format!("roll/{}", of.join("/")),
        Target::Read(a) => format!("read:{}", a.key()),
        Target::End => "end".into(),
        Target::Leave => "leave".into(),
    }
}

fn put_choice(out: &mut String, c: &Choice) {
    line!(out, "* {}\n{} {}", c.label, cond(&c.cond), target(&c.target));
    c.effects.iter().for_each(|e| line!(out, "{}", effect(e)));
}

fn put_hub(out: &mut String, h: &Hub) {
    line!(out, "@ {} {} {} {}\n{}", h.id, or(h.who), h.optional, cond(&h.when), h.title);
    match &h.anchor {
        Anchor::Mark { map } => line!(out, "mark {map}"),
        Anchor::Graft { dialogue, keep } => line!(out, "graft {dialogue} {keep}"),
        Anchor::Creature(id) => line!(out, "creature {id}"),
        Anchor::Talk { person, ask } => line!(out, "talk {person} {ask}"),
    }
    for n in &h.nodes {
        line!(out, ": {} {}", n.id, or(n.who));
        n.lines.iter().for_each(|l| line!(out, "{l}"));
        n.asides.iter().for_each(|(when, l)| line!(out, "[{}] {l}", cond(when)));
        n.choices.iter().for_each(|c| put_choice(out, c));
    }
}

fn answers(kind: &str, all: &[Answer]) -> String {
    all.iter().fold(kind.to_string(), |out, a| format!("{out} {}/{}/{}", a.hub, a.node, a.choice))
}

fn put_thread(out: &mut String, t: &Thread) {
    line!(out, "@thread {}\n{}", t.id, t.question);
    line!(out, "{}\n{}\n{}", answers("open", &t.open), answers("turn", &t.turn), answers("tie", &t.tie));
    line!(out, "{}\n{}\n{}\n{}\n{}", t.kept, t.say, t.reply, t.local, t.away);
    if let Some(a) = &t.accounts {
        line!(out, "{}\n{}\n{}\n{}", a.asked, a.home, a.abroad, a.late);
    }
    for p in &t.parts {
        line!(out, "{} {}", answers(p.nature.name(), std::slice::from_ref(&p.answer)), p.line);
    }
    t.differ.iter().for_each(|d| line!(out, "differ {d}"));
}

fn put_ending(out: &mut String, e: &Ending) {
    line!(out, "@ending {} {}\n{}\n{}", e.id, cond(&e.when), e.title, e.hum);
    e.homecoming.iter().for_each(|l| line!(out, "> {l}"));
    e.close.iter().for_each(|l| line!(out, "< {l}"));
    line!(out, "{}\n{}", e.takes, e.echo);
}

pub fn put_graph(out: &mut String, g: &Graph) {
    g.hubs.iter().for_each(|h| put_hub(out, h));
    g.threads.iter().for_each(|t| put_thread(out, t));
    for one in &g.gathers {
        line!(out, "@gather {}\n{}", one.id, one.line);
        one.threads.iter().for_each(|t| line!(out, "{t}"));
    }
    g.endings.iter().for_each(|e| put_ending(out, e));
    g.tells.iter().for_each(|(want, l)| line!(out, "@tell {want} {l}"));
}

/// `files` with their names, read one after another.
pub fn read_graph(files: &[(&str, &str)]) -> Result<Vec<u8>, String> {
    let mut g = Graph::default();
    for (name, raw) in files {
        graph::parse::parse_into(&mut g, name, raw)?;
    }
    let mut out = String::new();
    put_graph(&mut out, &g);
    Ok(out.into_bytes())
}

pub fn decisions() -> String {
    let mut out = String::new();
    put_graph(&mut out, graph());
    graph().hubs.iter().for_each(|h| line!(out, "{}", or(graph::hub_map(h))));
    Appetite::ALL.iter().for_each(|a| line!(out, "{} {:?}", a.key(), a.act()));
    for c in [
        Cue::Blip, Cue::Confirm, Cue::Cancel, Cue::Step, Cue::Door, Cue::Heal, Cue::Hit, Cue::Trust, Cue::Tame,
        Cue::Chime, Cue::Victory,
    ] {
        line!(out, "{}", cue(Some(c)));
    }
    for t in &graph().threads {
        for key in ["home", "away", "late", "Sonus", "Vigilia", "nobody"] {
            line!(out, "{}", or(t.telling(key)));
        }
    }
    out
}

/// A cue by the name a shell knows it by.
pub fn cue(c: Option<Cue>) -> String {
    c.map_or("-".into(), |c| serde_json::to_value(c).unwrap().as_str().unwrap().to_string())
}

// ---------- The maps ----------

/// Where in a list something is, given a borrow of it.
fn row<T>(all: &[T], one: Option<&T>) -> String {
    or(one.map(|one| all.iter().position(|x| std::ptr::eq(x, one)).unwrap()))
}

pub fn put_map(out: &mut String, m: &MapDef) {
    line!(out, "{} {} {} {} {} {} {}", m.id, m.interior, m.wild_rate, m.spawn_x, m.spawn_y, m.width, m.height);
    line!(out, "{}\n{}", m.name, m.region);
    m.wild_pool.iter().for_each(|id| line!(out, "wild {id}"));
    for y in -1..=m.height {
        line!(out, "{}", (-1..=m.width).map(|x| m.tile(x, y).to_char()).collect::<String>());
    }
    for p in &m.portals {
        line!(out, "P {} {} {} {} {} {}", p.x, p.y, p.target_map, p.target_x, p.target_y, or(p.req_flag.as_ref()));
    }
    m.npcs.iter().for_each(|n| line!(out, "N {} {} {} {}", n.x, n.y, n.id, n.species_id));
    m.chests.iter().for_each(|c| line!(out, "C {} {} {} {} {}", c.x, c.y, c.id, c.item_spec, c.qty));
    m.signs.iter().for_each(|s| line!(out, "S {} {} {}", s.x, s.y, s.text));
    m.traces.iter().for_each(|t| line!(out, "T {} {} {} {} {} {}", t.x, t.y, t.id, t.board.0, t.board.1, t.name));
    for y in -1..=m.height {
        for x in -1..=m.width {
            let (p, n, c, s) = (m.portal_at(x, y), m.npc_at(x, y), m.chest_at(x, y), m.sign_at(x, y));
            if p.is_some() || n.is_some() || c.is_some() || s.is_some() {
                line!(out, "{x} {y} {} {} {} {}", row(&m.portals, p), row(&m.npcs, n), row(&m.chests, c), row(&m.signs, s));
            }
        }
    }
    let mut ground = mark_ground(m);
    ground.sort();
    ground.iter().for_each(|(x, y)| line!(out, "{x},{y}"));
}

pub fn read_map(raw: &str) -> Result<Vec<u8>, String> {
    let mut out = String::new();
    put_map(&mut out, &MapDef::parse(raw)?);
    Ok(out.into_bytes())
}

pub fn maps() -> String {
    let world = World::shared();
    let mut out = String::new();
    for m in world.maps.values() {
        put_map(&mut out, m);
        folk::spots(&m.id).iter().for_each(|(x, y)| line!(out, "spot {x} {y}"));
    }
    line!(out, "{}", world.map("nowhere").id);
    for c in "#.,\"~=_+BRDVLHZTd".chars() {
        let t = TileKind::from_char(c);
        assert_eq!(t.to_char(), c);
        write!(out, "{} {}", t.as_str(), or(t.blocked_message())).unwrap();
        for i in 0..6 {
            let mut p = GameState::new(0).player;
            p.abilities.clear();
            p.key_items.clear();
            match i {
                0..=3 => drop(p.abilities.insert([Ability::VineStep, Ability::ResonantTap, Ability::LanternLure, Ability::AetherStep][i])),
                4 => drop(p.key_items.insert(KeyItem::HematiteKey)),
                _ => {}
            }
            out.push(if t.is_walkable(&p) { '1' } else { '0' });
        }
        out.push('\n');
    }
    out
}

// ---------- A state ----------

/// Everyone who keeps a post, in the order of the tables, from the cut.
pub fn posted() -> &'static [String] {
    static IDS: OnceLock<Vec<String>> = OnceLock::new();
    IDS.get_or_init(|| {
        let mut ids = crate::prose::ids();
        ids.dedup();
        ids
    })
}

pub fn put_talk(out: &mut String, d: &DialogueState) {
    line!(out, "{}|{}|{}|{}|{}|{}", d.id, d.speaker, or(d.speaker_slug.as_ref()), or(d.after_action.as_ref()), d.line_idx, d.choice_idx);
    d.lines.iter().for_each(|l| line!(out, "> {l}"));
    d.choices.iter().for_each(|c| line!(out, "* {} -> {}", c.label, c.next_id));
}

pub fn status(s: ThreadStatus) -> &'static str {
    match s {
        ThreadStatus::Loose => "loose",
        ThreadStatus::Tied => "tied",
        ThreadStatus::GoneBy => "gone by",
    }
}

fn mask(s: &GameState, node: &'static graph::Node) -> u32 {
    graph::available(s, node).iter().fold(0, |bits, (i, _)| bits | 1 << i)
}

fn offers(s: &GameState, id: &str) -> bool {
    let mut d = DialogueState { id: id.into(), ..s.dialogue.clone().unwrap_or_else(blank) };
    d.choices.clear();
    graph::graft(s, &mut d).is_some()
}

fn blank() -> DialogueState {
    strata_core::dialogue::make_dialogue("", "", None, vec![], vec![], None)
}

/// What everybody the maps have would open with, and the parts of the graph's reading that only
/// the view and the Journal ask for.
fn put_openings(out: &mut String, s: &GameState, world: &World) {
    let all = world.maps.values().flat_map(|m| m.npcs.iter().map(|n| n.id.as_str()));
    for id in all.chain(["cottage_bed"]) {
        line!(out, "@ {id} {}", view::beckons(s, id));
        if let Some((d, active)) = dialogue::preview_npc_dialogue(s, id) {
            put_talk(out, &d);
            line!(out, "{}", or(active.map(|(hub, node)| format!("{hub}/{node}"))));
        }
    }
    line!(out, "{}", graph::hum(s));
    graph::open_marks(s).iter().for_each(|(h, x, y)| line!(out, "{} {x},{y}", h.id));
    graph::journal(s).iter().for_each(|(title, label, unpicked)| line!(out, "{title} > {label} {unpicked}"));
}

pub fn sight(s: &GameState) -> String {
    let world = World::shared();
    let mut out = String::new();
    let day = folk::now(s).map(|n| format!("{} {} {} {} {} {}", n.day, n.name(), n.wedding(), n.wed(), n.market(), n.contest()));
    let (hour, planks, at) = folk::scene(s);
    line!(out, "{} {} {} {} {planks} {}", or(day), folk::on_doorstep(s), folk::hushed(s), or(hour.map(|n| n.name())), or(at.map(|(x, y)| format!("{x},{y}"))));

    line!(out, "{} {}", or(graph::leaning(s).map(|l| l.key())), graph::resolve_ending(s).id);
    for l in [Lean::Listen, Lean::Strike, Lean::Hush, Lean::Bargain, Lean::Rest] {
        line!(out, "{}", graph::tally(s, l));
    }
    for f in graph::threads(s) {
        line!(out, "{} {} {} {} {}", f.thread.id, f.opened, or(f.turned), or(f.tied), status(f.status));
    }

    for h in &graph().hubs {
        out += if graph::is_open(s, h) { "open" } else { "shut" };
        h.nodes.iter().for_each(|n| write!(out, " {}", mask(s, n)).unwrap());
        out.push('\n');
        if let Anchor::Graft { dialogue, .. } = &h.anchor {
            dialogue.split(',').for_each(|id| line!(out, "{id} {}", offers(s, id)));
        }
    }

    for m in world.maps.values() {
        for p in folk::people(s, m) {
            let found = folk::person_at(s, m, p.x, p.y).map(|q| q.id);
            line!(out, "{} {} {} {} {} {} {}", p.id, or(p.species_id), p.x, p.y, folk::name_of(&p), or(found), or(folk::doing(s, p.id)));
        }
    }
    let here = world.map(&s.player.map_id);
    for y in 0..here.height {
        line!(out, "{}", (0..here.width).map(|x| folk::tile(s, here, x, y).to_char()).collect::<String>());
    }

    for id in posted() {
        line!(out, "@ {id} {} {}", or(folk::home_of(id)), view::beckons(s, id));
        line!(out, "{}\n{}", or(folk::gossip(s, id)), or(folk::doing(s, id)));
        if let Some(d) = folk::talk(s, id) {
            put_talk(&mut out, &d);
        }
    }
    line!(out, "{}", folk::talk(s, "nobody").is_none());
    put_openings(&mut out, s, world);

    for p in &here.portals {
        line!(out, "{} {} {}", p.target_map, roads::ready(s, p), or(roads::asks(s, p).map(|d| d.name())));
    }
    // The view asks the same of the core's own copy.
    let seen = build_view(s, world);
    let gates: Vec<bool> = seen.map.entities.iter().filter(|e| e.kind == "portal").map(|e| e.active).collect();
    assert_eq!(gates, here.portals.iter().map(|p| roads::ready(s, p)).collect::<Vec<_>>());
    roads::desk(s).iter().for_each(|c| line!(out, "* {} -> {}", c.label, c.next_id));
    line!(out, "{}", or(raising::lead(s).map(|_| 0)));
    for c in &s.party {
        line!(out, "{}", Distinctive::ALL.iter().map(|&d| if raising::can_study(s, c, d) { '1' } else { '0' }).collect::<String>());
    }
    out
}

// ---------- A seed ----------

pub fn deal(seed: u64) -> String {
    let world = World::shared();
    let mut out: String = graph().hubs.iter().map(|h| if present(seed, h) { '1' } else { '0' }).collect();
    out.push('\n');
    for s in ALL_SPECIES {
        line!(out, "{} {}", appetite(seed, s.slug) as u8, tell(seed, s.slug));
    }
    world.maps.keys().for_each(|m| line!(out, "{}", or(visitor(seed, world, m))));
    for h in &graph().hubs {
        for n in &h.nodes {
            for (i, c) in n.choices.iter().enumerate() {
                if let Target::Roll(of) = &c.target {
                    line!(out, "{}", roll(seed, &h.id, &n.id, i, of));
                }
            }
        }
    }
    out
}

/// How one thread stands, and whether each of its answers can be come to.
pub fn tie(s: &GameState, t: &'static Thread) -> String {
    let mut out = String::new();
    match t.read(s) {
        Some(f) => line!(out, "{} {} {} {}", f.opened, or(f.turned), or(f.tied), status(f.status)),
        None => line!(out, "-"),
    }
    for a in t.open.iter().chain(&t.turn).chain(&t.tie) {
        let h = graph().hub(&a.hub).unwrap();
        line!(out, "{} {} {} {}", present(s.seed, h), graph::is_open(s, h), mask(s, &h.nodes[0]), mask(s, h.node(&a.node).unwrap()));
    }
    out
}

/// Everything anybody could answer with, from what the folk are saying now.
pub fn choices(s: &GameState) -> BTreeSet<String> {
    posted().iter().filter_map(|id| folk::talk(s, id)).flat_map(|d| d.choices).map(|c| c.next_id).collect()
}
