//! The decision matrix: every optional decision in Strata, declared as data in
//! `assets/graph/*.graph` and run by the one engine in here.
//!
//! The fixed story (the twelve beats) lives in `dialogue.rs`. The graph is
//! woven around it at four kinds of anchor: marks on the ground, extra
//! answers grafted onto existing conversations, creatures spoken to
//! mid-battle, and things to ask a neighbour on a second stop. It can push the story forward; it has no means to pull it back.

use alloc::string::String;
pub mod engine;
pub mod model;
pub mod parse;
pub mod seed;
mod threads;
pub use threads::*;

use alloc::collections::BTreeSet;
use crate::once::Once;

pub use engine::*;
pub use model::*;

const FILES: &[(&str, &str)] = &[
    ("shallows.graph", include_str!("../../assets/graph/shallows.graph")),
    ("grown.graph", include_str!("../../assets/graph/grown.graph")),
    ("stone.graph", include_str!("../../assets/graph/stone.graph")),
    ("deep.graph", include_str!("../../assets/graph/deep.graph")),
    ("sky.graph", include_str!("../../assets/graph/sky.graph")),
    ("rim.graph", include_str!("../../assets/graph/rim.graph")),
    ("creatures.graph", include_str!("../../assets/graph/creatures.graph")),
    ("roads.graph", include_str!("../../assets/graph/roads.graph")),
    ("threads.graph", include_str!("../../assets/graph/threads.graph")),
    // Its marks come after all the others, so that nothing planted before them is moved.
    ("accounts.graph", include_str!("../../assets/graph/accounts.graph")),
    ("endings.graph", include_str!("../../assets/graph/endings.graph")),
];

/// The whole graph, parsed once.
pub fn graph() -> &'static Graph {
    static GRAPH: Once<Graph> = Once::new();
    GRAPH.get_or_init(|| {
        let mut g = Graph::default();
        for (name, raw) in FILES {
            if let Err(e) = parse::parse_into(&mut g, name, raw) {
                panic!("embedded graph must be valid: {e}");
            }
        }
        g
    })
}

/// Only the finished graph is indexed. A bucket narrows the search,
/// and the whole id still decides it, including for an old save.
struct Entry {
    hub: &'static Hub,
    threads: alloc::vec::Vec<usize>,
}

fn entry(id: &str) -> Option<&'static Entry> {
    use alloc::vec::Vec;
    static INDEX: Once<Vec<Vec<Entry>>> = Once::new();
    let bucket = |key: &str| key.bytes().fold(0u8, |h, b| h.wrapping_mul(31).wrapping_add(b)) as usize;
    let table = INDEX.get_or_init(|| {
        let mut table: Vec<Vec<Entry>> = (0..256).map(|_| Vec::new()).collect();
        for hub in &graph().hubs {
            table[bucket(&hub.id)].push(Entry { hub, threads: Vec::new() });
        }
        for (i, t) in graph().threads.iter().enumerate() {
            for a in t.open.iter().chain(&t.turn).chain(&t.tie) {
                let e = table[bucket(&a.hub)].iter_mut().find(|e| e.hub.id == a.hub).unwrap();
                if e.threads.last() != Some(&i) { e.threads.push(i); }
            }
        }
        table
    });
    table[bucket(id)].iter().find(|e| e.hub.id == id)
}

pub(crate) fn hub_by_id(id: &str) -> Option<&'static Hub> {
    Some(entry(id)?.hub)
}

/// The map a mark or grafted conversation lives on, if it is tied to one place.
pub fn hub_map(hub: &Hub) -> Option<&str> {
    match &hub.anchor {
        Anchor::Mark { map } => Some(map.as_str()),
        Anchor::Graft { dialogue, .. } => {
            let first = dialogue.split(',').next()?;
            Some(match first {
                "limen_ready" | "limen_open" | "baiulus_npc" | "corvus_after"
                | "corvus_trade" | "strix_after" | "roundel_done" => "shallows",
                "mentor_first" | "mentor_progress" | "mentor_ready" => "cairn_study",
                "radix_intro" | "radix_after" | "agaricus_trade" | "agaricus_after"
                | "drosera_guard" => "grown",
                "spore_get" | "spore_after" | "lycoperdon_npc" => "conservatory",
                "vigil_npc" | "arcus_npc" | "chorus_intro" => "stone",
                "textrix_trade" | "textrix_after" | "tessera_after" | "libra_intro" => "loom_vault",
                "portitor_trade" | "portitor_after" | "sopor_sleep" | "talpa_sleep"
                | "cetus_intro" => "deep",
                "claviger_trade" | "claviger_after" | "grus_npc" | "custos_intro"
                | "excubitor_open" => "sky",
                "nidus_npc" | "reticulum_intro" | "reticulum_after" | "cervus_roadback"
                | "cervus_idle" | "mola_wake_intro" | "mola_awake_talk" => "quiet_rim",
                _ => return None,
            })
        }
        Anchor::Creature(_) | Anchor::Talk { .. } => None,
    }
}

impl Graph {
    pub fn hub(&self, id: &str) -> Option<&Hub> {
        self.hubs.iter().find(|h| h.id == id)
    }

    pub fn ending(&self, id: &str) -> Option<&Ending> {
        self.endings.iter().find(|e| e.id == id)
    }

    pub fn census(&self) -> Census {
        let mut c = Census {
            hubs: self.hubs.len(),
            endings: self.endings.len(),
            ..Census::default()
        };
        let mut flags = BTreeSet::new();
        for h in &self.hubs {
            match h.anchor {
                Anchor::Mark { .. } => c.marks += 1,
                Anchor::Graft { .. } => c.grafts += 1,
                Anchor::Creature(_) => c.creatures += 1,
                Anchor::Talk { .. } => c.talks += 1,
            }
            c.optional_hubs += h.optional as usize;
            c.conditions += h.when.literals().count();
            for n in &h.nodes {
                c.nodes += 1;
                c.conditions += n.asides.iter().map(|(when, _)| when.literals().count()).sum::<usize>();
                for ch in &n.choices {
                    c.edges += 1;
                    c.arcs += ch.target.arcs();
                    c.conditions += ch.cond.literals().count();
                    c.effects += ch.effects.len();
                    for e in &ch.effects {
                        if let Effect::Flag(f) = e {
                            flags.insert(f.as_str());
                        }
                    }
                }
            }
        }
        c.conditions += self
            .endings
            .iter()
            .map(|e| e.when.literals().count())
            .sum::<usize>();
        c.flags = flags.len();
        c
    }

    /// Graphviz source, for looking at the whole thing at once.
    pub fn to_dot(&self) -> String {
        let mut out = String::from("digraph strata {\n  rankdir=LR;\n  node [shape=box];\n");
        for h in &self.hubs {
            out.push_str(&format!(
                "  subgraph \"cluster_{}\" {{ label=\"{}\";\n",
                h.id, h.title
            ));
            for n in &h.nodes {
                out.push_str(&format!("    \"{0}/{1}\" [label=\"{1}\"];\n", h.id, n.id));
            }
            out.push_str("  }\n");
            for n in &h.nodes {
                for c in &n.choices {
                    let label = c.label.replace('"', "\\\"");
                    let mut to = c.target.nodes();
                    let done = format!("{}/done", h.id);
                    if to.is_empty() {
                        to = vec!["done"];
                    }
                    for t in to {
                        let dest = if t == "done" { done.clone() } else { format!("{}/{}", h.id, t) };
                        out.push_str(&format!(
                            "  \"{}/{}\" -> \"{}\" [label=\"{}\"];\n",
                            h.id, n.id, dest, label
                        ));
                    }
                }
            }
        }
        out.push_str("}\n");
        out
    }
}
