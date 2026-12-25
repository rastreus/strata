//! Field lessons belong to the walker in front. The desk reads the same
//! roads as the gates, including their landing squares and story locks.
use alloc::vec::Vec;
use crate::dialogue::{make_dialogue, open_dialogue};
use crate::species::species_by_id;
use crate::state::{DialogueChoice, GameState, Mood};
use crate::world::{PortalDef, World};
use crate::Distinctive::{self, *};
use crate::told::Cue;

struct Road {
    from: &'static str,
    to: &'static str,
    gift: Distinctive,
    line: &'static str,
    trace: &'static str,
}

const ROADS: [Road; 6] = [
    Road { from: "doorstep", to: "doorstep_pier", gift: Silentium,
        line: "The gate is asleep, and a sign on it says so. It has been woken by everyone who ever came this way, and it wakes shut.",
        trace: "" },
    Road { from: "shallows", to: "grown", gift: Vigilia,
        line: "A shoot has fallen asleep across the road. It needs someone to take the next watch.",
        trace: "Trace the shoot to Grown" },
    Road { from: "shallows", to: "stone", gift: Sonus,
        line: "There is a seam in the cliff just wide enough for a note. Your companion tries one, very low.",
        trace: "Trace the seam to Stone" },
    Road { from: "shallows", to: "deep", gift: Somnus,
        line: "The mist comes up to your chin. Each time your companion nods off, the mist does too.",
        trace: "Trace the mist to the Deep" },
    Road { from: "shallows", to: "sky", gift: Gravitas,
        line: "The wind has picked the road up by both ends. One good heavy foot might hold it down.",
        trace: "Trace the wind to the Sky" },
    Road { from: "sky", to: "quiet_rim", gift: Silentium,
        line: "The stair repeats each footfall louder than the last. At the top a great eyelid stirs.",
        trace: "Trace the stair to the Rim" },
];

/// The headless report reads the same gates as the player, including
/// crossings locked by the story alone.
pub fn crossings() -> impl Iterator<Item = (&'static str, &'static str, Option<Distinctive>, Vec<&'static str>)> {
    World::shared().maps.values().flat_map(|map| {
        map.portals.iter().filter_map(move |p| {
            let road = ROADS.iter().find(|r| r.from == map.id && r.to == p.target_map);
            let mut flags = Vec::new();
            if road.is_some_and(|r| !r.practice()) {
                flags.push("threshold_crossed");
            }
            flags.extend(p.req_flag.as_deref());
            (road.is_some() || !flags.is_empty()).then_some((
                map.id.as_str(), p.target_map.as_str(), road.map(|r| r.gift), flags,
            ))
        })
    })
}

impl Road {
    /// The gate on the Doorstep, which nobody comes back to.
    fn practice(&self) -> bool {
        self.from == "doorstep"
    }
    fn learned(&self, s: &GameState) -> bool {
        s.party
            .first()
            .is_some_and(|c| c.roads.contains(&self.gift))
    }
    fn open(&self, s: &GameState) -> bool {
        self.practice() || s.has_flag("threshold_crossed") && (self.to != "quiet_rim" || s.has_flag("excubitor_open"))
    }
}

pub fn ready(s: &GameState, p: &PortalDef) -> bool {
    p.req_flag.as_ref().is_none_or(|f| s.has_flag(f))
        && ROADS
            .iter()
            .filter(|r| r.from == s.player.map_id && r.to == p.target_map)
            .all(|r| r.open(s) && r.learned(s))
}

fn road(s: &GameState, p: &PortalDef) -> Option<&'static Road> {
    ROADS
        .iter()
        .find(|r| r.from == s.player.map_id && r.to == p.target_map)
}

/// What a barred gate would have the lead learn. It hangs over the gate, so the
/// asking is seen before anyone walks into it. Nothing while the story holds it shut.
pub fn asks(s: &GameState, p: &PortalDef) -> Option<Distinctive> {
    road(s, p)
        .filter(|r| r.open(s) && !r.learned(s))
        .map(|r| r.gift)
}

fn other(s: &GameState, r: &Road) -> Option<usize> {
    (1..s.party.len()).find(|&i| s.party[i].hp > 0 && s.party[i].roads.contains(&r.gift))
}

pub fn blocked(s: &mut GameState, p: &PortalDef) {
    if let Some(r) = road(s, p) {
        if r.open(s) && !s.party.is_empty() {
            let name = species_by_id(s.party[0].species_id).name;
            let gift = r.gift.name();
            let behind = other(s, r).map(|i| species_by_id(s.party[i].species_id).name);
            let ask = if crate::raising::can_study(s, &s.party[0], r.gift) {
                if s.lesson_due {
                    format!("Rest at a basin. Give {name} a lesson in {gift}.")
                } else {
                    format!("Win a battle or make a friend, then rest at a basin. Give {name} a lesson in {gift}.")
                }
            } else {
                format!("Befriend or defeat a creature of {gift}, then rest at a basin. Give {name} a lesson in {gift}.")
            };
            let go_first = behind.map(|b| format!("Let {b} go first"));
            let first = format!("first:{}", r.to);
            let mut choices = vec![];
            if let Some(label) = &go_first {
                choices.push((label.as_str(), first.as_str()));
            }
            choices.push(("Step back", "leave"));
            let mut lines = vec![r.line, &ask];
            if !r.practice() {
                lines.push("Walk this road once and you can trace it in your cottage notebook.");
            }
            let d = make_dialogue("road", gift, None, lines, choices, None);
            open_dialogue(s, d);
            return;
        }
        s.toast = Some(
            if r.to == "quiet_rim" {
                "Shut, and warm underneath. Excubitor leans against it."
            } else {
                "Limen holds all four roads."
            }
            .into(),
        );
    } else if p.target_map == "shallows" && crate::folk::on_doorstep(s) {
        s.toast = Some("Portitor would like a word first.".into());
    } else {
        s.toast = Some("Still asleep.".into());
    }
}

/// The roads the desk can trace: the lead has learned them, and somebody has walked
/// them. The first time to a country is always through its gate.
fn traced(s: &GameState) -> impl Iterator<Item = &'static Road> + '_ {
    ROADS
        .iter()
        .filter(|r| !r.practice() && r.open(s) && r.learned(s) && s.run.walked.contains(r.to))
}

/// Saves from before the walking was written down show it by where the player stands
/// and by what could only have been won there.
pub fn recall(s: &mut GameState) {
    for r in ROADS.iter().filter(|r| !r.practice()) {
        let won = match r.to {
            "grown" => "chime_growth",
            "stone" => "chime_stone",
            "deep" => "chime_deep",
            "sky" => "chime_sky",
            _ => "ordeal_won",
        };
        let inside = match s.player.map_id.as_str() {
            "conservatory" => "grown",
            "loom_vault" => "stone",
            at => at,
        };
        // There is no other way to the Rim than through the Sky.
        let past = r.to == "sky" && s.has_flag("excubitor_open");
        if inside == r.to || s.has_flag(won) || past {
            s.run.walked.insert(r.to.into());
        }
    }
}

pub fn desk(s: &GameState) -> Vec<DialogueChoice> {
    let mut choices = vec![];
    for r in traced(s) {
        choices.push(DialogueChoice {
            label: r.trace.into(),
            next_id: format!("trace:{}", r.to),
        });
    }
    if !choices.is_empty() {
        choices.insert(
            0,
            DialogueChoice {
                label: "Close the notebook".into(),
                next_id: "leave".into(),
            },
        );
    }
    choices
}

pub fn answer(s: &mut GameState, world: &World, id: &str) -> Option<Cue> {
    let (action, to) = id.split_once(':')?;
    let r = ROADS.iter().find(|r| r.to == to && r.open(s))?;
    match action {
        "first" if s.player.map_id == r.from => {
            let i = other(s, r)?;
            s.party.swap(0, i);
            s.toast = Some(format!("{} leads. Step through.", species_by_id(s.party[0].species_id).name));
            Some(Cue::Chime)
        }
        "trace" if s.player.map_id == "cottage" && traced(s).any(|t| t.to == to) => {
            let p = world
                .map(r.from)
                .portals
                .iter()
                .find(|p| p.target_map == to)?;
            arrive(s, world, p);
            Some(Cue::Door)
        }
        _ => None,
    }
}

pub fn arrive(s: &mut GameState, world: &World, p: &PortalDef) {
    let island = crate::folk::on_doorstep(s);
    if island && p.target_map == "shallows" {
        crate::doorstep::land(s);
        s.toast = Some(world.map(&p.target_map).name.clone());
        return;
    }
    if let Some(r) = road(s, p) {
        if !island {
            s.run.walked.insert(r.to.into());
        }
        let lead = &mut s.party[0];
        if species_by_id(lead.species_id).distinctive == r.gift {
            lead.mood = Mood::Eager;
        }
    }
    let from = core::mem::replace(&mut s.player.map_id, p.target_map.clone());
    s.player.x = p.target_x;
    s.player.y = p.target_y;
    s.toast = Some(world.map(&p.target_map).name.clone());
    if !island {
        crate::folk::crossed(s, &from);
    }
}

#[test]
fn no_passage_or_desk_fare_depends_on_seeking() {
    let mut a = GameState::new(42);
    for map in World::shared().maps.values() {
        a.player.map_id = map.id.clone();
        for p in &map.portals {
            for unlocked in [false, true] {
                let mut plain = a.clone();
                if unlocked {
                    plain.set_flag("threshold_crossed");
                    plain.set_flag("excubitor_open");
                    if let Some(f) = &p.req_flag { plain.set_flag(f); }
                    let mut lead = crate::state::Companion::new(4, 1, 0, "Shallows");
                    lead.roads.extend(Distinctive::ALL);
                    plain.party.push(lead);
                    recall(&mut plain);
                }
                let mut known = plain.clone();
                known.run.standing.insert(map.id.clone(), 9);
                known.run.rewarded.extend(crate::graph::graph().threads.iter().map(|t| t.id.clone()));
                known.lesson_due = true;
                known.run.seeking_hours = 5;
                assert_eq!(ready(&plain, p), ready(&known, p));
                assert_eq!(asks(&plain, p), asks(&known, p));
                let fares = |s| desk(s).into_iter().map(|c| (c.label, c.next_id)).collect::<Vec<_>>();
                assert_eq!(fares(&plain), fares(&known));
            }
        }
    }
}

/// Two whole journeys on every matrix seed. Wherever the story moves, a traveller who has
/// earned everything seeking can earn meets the same doors, answers, prices and ending as
/// one who has earned none of it.
#[test]
fn nothing_along_a_whole_journey_reads_what_seeking_earned() {
    use alloc::string::ToString;
    use crate::graph::{self, graph};
    use crate::pilot::{Pilot, Profile};
    let world = World::shared();
    let mut looked = 0;
    for seed in [42, 7, 1234] {
        for profile in [Profile::Befriend, Profile::Idler] {
            let mut pilot = Pilot::new(seed, profile);
            pilot.run().unwrap();
            assert!(!pilot.game.state.run.rewarded.is_empty());
            let mut game = crate::Game::new(seed);
            let mut last = None;
            for cmd in pilot.trace {
                game.step(cmd);
                let s = &game.state;
                let now = (s.player.map_id.clone(), s.run.decisions.len(), s.flags.len(), s.player.pebbles);
                if last.as_ref() == Some(&now) { continue; }
                last = Some(now);
                looked += 1;
                let (mut none, mut all) = (s.clone(), s.clone());
                none.lesson_due = false;
                none.run.seeking_hours = 0;
                none.run.rewarded.clear();
                none.run.standing.clear();
                none.run.familiar.clear();
                none.run.heard.clear();
                all.lesson_due = true;
                all.run.seeking_hours = 6;
                all.run.rewarded.extend(graph().threads.iter().map(|t| t.id.clone()));
                all.run.heard.push(crate::state::Heard {
                    thread: "bucket".to_string(),
                    telling: "home".to_string(),
                    who: "oniscus-basalt".to_string(),
                    map: "shallows".to_string(),
                });
                for map in world.maps.keys() {
                    all.run.standing.insert(map.clone(), 9);
                    all.run.familiar.entry(map.clone()).or_default()
                        .extend(["met:a", "read:b", "tied:c"].map(alloc::string::String::from));
                }
                for h in &graph().hubs {
                    assert_eq!(graph::is_open(&none, h), graph::is_open(&all, h), "{}", h.id);
                    for c in h.nodes.iter().flat_map(|n| &n.choices) {
                        assert_eq!(graph::holds(&none, &c.cond), graph::holds(&all, &c.cond), "{}: {}", h.id, c.label);
                    }
                }
                assert_eq!(graph::resolve_ending(&none).id, graph::resolve_ending(&all).id);
                let offers = |s: &GameState| desk(s).into_iter().map(|c| (c.label, c.next_id)).collect::<Vec<_>>();
                assert_eq!(offers(&none), offers(&all));
                for p in &world.maps[&s.player.map_id].portals {
                    assert_eq!(ready(&none, p), ready(&all, p), "{}", p.target_map);
                    assert_eq!(asks(&none, p), asks(&all, p), "{}", p.target_map);
                }
                for s in [&mut none, &mut all] {
                    crate::folk::answer(s, "buy:biscuit").unwrap();
                }
                assert_eq!(none.player.pebbles, all.player.pebbles);
            }
        }
    }
    assert!(looked > 1000, "{looked}");
}
