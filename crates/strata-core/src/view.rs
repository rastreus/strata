use alloc::{string::{String, ToString}, vec::Vec};
use serde::Serialize;

use crate::dialogue::preview_npc_dialogue;
use crate::distinctive::Force;
use crate::folk;
use crate::graph;
use crate::raising::{lead, LESSONS};
use crate::species::{species_by_id, species_by_slug, ALL_SPECIES};
use crate::state::{
    Ability, ActKind, BattleOutcome, Chime, Companion, GameState, ItemKind, KeyItem, Mode, StoryBeat,
};
use crate::world::World;

#[derive(Debug, Clone, Serialize)]
pub struct MapEntityView {
    pub kind: &'static str,
    pub id: String,
    pub name: String,
    pub slug: Option<&'static str>,
    pub svg_file: Option<&'static str>,
    pub x: i32,
    pub y: i32,
    pub active: bool,
    /// Has a decision waiting beyond its usual conversation.
    pub beckons: bool,
    /// The distinctive a barred gate asks of whoever leads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asks: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThreadView {
    pub place: String,
    pub question: &'static str,
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kept: Option<&'static str>,
    /// What people say of it until it is looked at, and what companions add at any time.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<AccountView>,
    /// On the stair only: the line this thread draws together under. It says
    /// what belongs together, and stops there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gather: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccountView {
    pub who: &'static str,
    pub place: String,
    pub line: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct DecisionView {
    pub place: &'static str,
    pub choice: &'static str,
    pub unpicked: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct EndingView {
    pub id: &'static str,
    pub title: &'static str,
    pub lines: Vec<String>,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct MapView<T = Vec<String>, E = Vec<MapEntityView>> {
    pub id: String,
    pub name: String,
    pub region: String,
    pub interior: bool,
    pub width: i32,
    pub height: i32,
    pub tiles: T,
    pub entities: E,
}

#[derive(Debug, Clone, Serialize)]
pub struct CompanionView {
    pub species_id: u8,
    pub slug: &'static str,
    pub name: &'static str,
    pub svg_file: &'static str,
    pub distinctive: &'static str,
    pub level: u32,
    pub bond_xp: u32,
    pub bond_next: u32,
    pub hp: i32,
    pub max_hp: i32,
    pub attack: i32,
    pub defence: i32,
    pub lessons: u32,
    pub roads: Vec<&'static str>,
    pub lessons_max: u32,
    pub mood: &'static str,
    pub skill_name: &'static str,
    pub met_in: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ItemView {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub qty: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyItemView {
    pub name: &'static str,
    pub desc: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct BeatView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<&'static str>,
    pub index: u8,
    pub label: &'static str,
    pub summary: &'static str,
    pub visited: bool,
    pub current: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct BestiaryItemView {
    pub id: u8,
    pub slug: &'static str,
    pub name: &'static str,
    pub svg_file: &'static str,
    pub stratum: u8,
    pub temperament: &'static str,
    pub distinctive: &'static str,
    pub field_note: &'static str,
    pub seen: bool,
    pub befriended: bool,
    pub defeated: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DialogueView {
    pub id: String,
    pub speaker: String,
    pub speaker_slug: Option<String>,
    pub speaker_svg: Option<&'static str>,
    pub text: String,
    pub has_more: bool,
    pub choices: Vec<String>,
    pub choice_idx: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct BattleView {
    pub enemy_id: u8,
    pub enemy_slug: &'static str,
    pub enemy_name: String,
    pub enemy_svg: &'static str,
    pub enemy_hp: i32,
    pub enemy_max_hp: i32,
    pub enemy_level: u32,
    pub temperament: &'static str,
    pub distinctive: &'static str,
    /// How the lead's blows land on it, and its on them: hard, even, or soft.
    pub strikes: &'static str,
    pub struck: &'static str,
    pub trust: i32,
    pub trust_needed: i32,
    pub inspected: bool,
    pub preferred_acts: Vec<&'static str>,
    pub is_boss: bool,
    pub can_flee: bool,
    pub outcome: &'static str,
    pub log: Vec<String>,
    pub can_speak: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct GameView<
    T = Vec<String>,
    E = Vec<MapEntityView>,
    C = Vec<CompanionView>,
    I = Vec<ItemView>,
    Bt = Vec<BeatView>,
    Bs = Vec<BestiaryItemView>,
    F = Vec<String>,
    D = Vec<DecisionView>,
    Th = Vec<ThreadView>,
> {
    pub mode: &'static str,
    pub turn: u64,
    pub seed: u64,
    pub map: MapView<T, E>,
    pub player_x: i32,
    pub player_y: i32,
    pub facing: &'static str,
    pub hp: i32,
    pub max_hp: i32,
    pub sp: i32,
    pub max_sp: i32,
    pub level: u32,
    pub xp: u32,
    pub xp_next: u32,
    pub pebbles: u32,
    pub abilities: Vec<&'static str>,
    pub chimes: Vec<&'static str>,
    pub party: C,
    pub sanctuary: C,
    pub items: I,
    pub key_items: Vec<KeyItemView>,
    pub act: &'static str,
    pub current_beat_index: u8,
    pub current_beat_label: &'static str,
    pub beats_visited: usize,
    pub beats: Bt,
    pub seen_count: usize,
    pub befriend_count: usize,
    pub total_species: usize,
    pub bestiary: Bs,
    pub dialogue: Option<DialogueView>,
    pub battle: Option<BattleView>,
    pub menu_tab: usize,
    pub menu_cursor: usize,
    pub toast: Option<String>,
    pub ended_note: Option<String>,
    pub battles_won_fight: u32,
    pub battles_won_befriend: u32,
    pub trading_complete: bool,
    pub flags: F,
    pub available_actions: Vec<String>,
    /// The day and the hour of it. None before landing.
    pub when: Option<String>,
    /// The Roundel's reading of the run so far.
    pub hum: &'static str,
    pub decisions: D,
    pub threads: Th,
    pub ending: Option<EndingView>,
    pub endings_total: usize,
}

fn companion_view(c: &Companion) -> CompanionView {
    let sp = species_by_id(c.species_id);
    CompanionView {
        species_id: c.species_id,
        slug: sp.slug,
        name: sp.name,
        svg_file: sp.svg_file,
        distinctive: sp.distinctive.name(),
        level: c.level,
        bond_xp: c.bond_xp,
        bond_next: c.bond_next(),
        hp: c.hp,
        max_hp: c.max_hp,
        attack: c.attack(),
        defence: c.defence(),
        lessons: c.lessons_taken(),
        roads: c.roads.iter().map(|r| r.name()).collect(),
        lessons_max: LESSONS,
        mood: c.mood.name(),
        skill_name: sp.skill_name,
        met_in: c.met_in.clone(),
    }
}

pub fn build_view(state: &GameState, world: &World) -> GameView {
    let map = world.map(&state.player.map_id);
    view_with(
        state,
        world,
        tile_rows(state, map),
        entity_views(state, world, map),
        companion_views(&state.party),
        companion_views(&state.sanctuary),
        item_views(state),
        beat_views(state),
        bestiary_items(state),
        state.flags.iter().cloned().collect(),
        decision_views(state),
        thread_views(state, world),
    )
}

pub(crate) fn entity_views(state: &GameState, world: &World, map: &crate::world::MapDef) -> Vec<MapEntityView> {
    let mut entities = Vec::new();
    for npc in folk::people(state, map) {
        let Some(sp) = npc.species_id.map(species_by_id) else {
            entities.push(MapEntityView {
                kind: "prop",
                id: npc.id.to_string(),
                name: folk::name_of(&npc).to_string(),
                slug: None,
                svg_file: None,
                x: npc.x,
                y: npc.y,
                active: true,
                beckons: false,
                asks: None,
            });
            continue;
        };
        let npc_beckons = beckons(state, npc.id);
        let active = match npc.id {
            "spore_pickup" => !state.has_flag("spore_taken") || npc_beckons,
            _ => true,
        };
        entities.push(MapEntityView {
            kind: "npc",
            id: npc.id.to_string(),
            name: folk::name_of(&npc).to_string(),
            slug: Some(sp.slug),
            svg_file: Some(sp.svg_file),
            x: npc.x,
            y: npc.y,
            active,
            beckons: npc_beckons,
            asks: None,
        });
    }
    for chest in &map.chests {
        entities.push(MapEntityView {
            kind: "chest",
            id: chest.id.clone(),
            name: "Cache".to_string(),
            slug: None,
            svg_file: None,
            x: chest.x,
            y: chest.y,
            active: !state.has_flag(&chest.id),
            beckons: false,
            asks: None,
        });
    }
    for t in &map.traces {
        entities.push(MapEntityView {
            kind: "trace",
            id: t.id.clone(),
            name: t.name.clone(),
            slug: None,
            svg_file: None,
            x: t.x,
            y: t.y,
            active: true,
            beckons: false,
            asks: None,
        });
    }
    for p in &map.portals {
        let unlocked = crate::roads::ready(state, p);
        entities.push(MapEntityView {
            kind: "portal",
            id: p.target_map.clone(),
            name: world.map(&p.target_map).name.clone(),
            slug: None,
            svg_file: None,
            x: p.x,
            y: p.y,
            active: unlocked,
            beckons: false,
            asks: crate::roads::asks(state, p).map(|d| d.name().to_string()),
        });
    }
    for (hub, x, y) in graph::open_marks(state) {
        entities.push(MapEntityView {
            kind: "mark",
            id: hub.id.clone(),
            name: hub.title.clone(),
            slug: None,
            svg_file: None,
            x,
            y,
            active: true,
            beckons: true,
            asks: None,
        });
    }
    entities
}

pub(crate) fn tile_rows(state: &GameState, map: &crate::world::MapDef) -> Vec<String> {
    let mut rows = Vec::with_capacity(map.height as usize);
    for y in 0..map.height {
        let mut row = String::with_capacity(map.width as usize);
        for x in 0..map.width {
            row.push(folk::tile(state, map, x, y).to_char());
        }
        rows.push(row);
    }
    rows
}

pub(crate) fn companion_views(list: &[Companion]) -> Vec<CompanionView> {
    list.iter().map(companion_view).collect()
}

pub(crate) fn item_views(state: &GameState) -> Vec<ItemView> {
    ItemKind::ALL
        .iter()
        .map(|&it| ItemView {
            id: it.id(),
            name: it.name(),
            desc: it.desc(),
            qty: state.item_count(it),
        })
        .collect()
}

fn beat_closed(state: &GameState, beat: StoryBeat) -> bool {
    state.visited_beats.contains(&beat)
        && (beat != state.current_beat || state.has_flag("elixir_returned"))
}

pub(crate) fn beat_line(state: &GameState) -> &'static str {
    // Let Portitor say it first.
    if state.mode == Mode::Title || state.dialogue.as_ref().is_some_and(|d| d.id == "crossing") {
        ""
    } else if beat_closed(state, state.current_beat) {
        state.current_beat.label()
    } else {
        state.current_beat.question()
    }
}

pub(crate) fn beat_views(state: &GameState) -> Vec<BeatView> {
    StoryBeat::ALL
        .iter()
        .map(|&b| {
            let closed = beat_closed(state, b);
            let current = state.current_beat == b && !closed && !beat_line(state).is_empty();
            BeatView {
                index: b.index(),
                question: current.then(|| b.question()),
                label: if closed { b.label() } else { "" },
                summary: if closed { b.summary() } else { "" },
                visited: state.visited_beats.contains(&b),
                current,
            }
        })
        .collect()
}

pub(crate) fn thread_views(state: &GameState, world: &World) -> Vec<ThreadView> {
    use graph::ThreadStatus;
    // Decision 13: the threads gather only on the stair, so the shape arrives
    // late for everyone. Until then no save shows which threads belong together,
    // in the page, the view or the state layer.
    let on_the_stair = state.current_beat.act_number() == 3;
    let g = graph::graph();
    graph::threads(state)
        .into_iter()
        .map(|found| {
            let opener = &state.run.decisions[found.opened].hub;
            let hub = graph::graph().hub(opener).unwrap();
            // A graft belongs to its speaker's room, even after we leave it.
            let place = graph::hub_map(hub)
                .map(|m| &world.map(m).name)
                .unwrap_or(&hub.title);
            let has_late = state.run.heard.iter().any(|h| h.thread == found.thread.id && h.telling == "late");
            let accounts = state.run.heard.iter()
                .filter(|h| h.thread == found.thread.id)
                // Once she has seen for herself, hearsay leaves the page and stays in the save.
                .filter(|h| found.tied.is_none() || !matches!(h.telling.as_str(), "home" | "away" | "late"))
                // Once news has coalesced, the revised account replaces the stale abroad one on the page.
                .filter(|h| !has_late || h.telling != "away")
                .filter_map(|h| Some(AccountView {
                    who: species_by_slug(&h.who)?.name,
                    place: world.maps.get(&h.map)?.name.clone(),
                    line: found.thread.telling(&h.telling)?,
                }))
                .collect();
            let gather = on_the_stair
                .then(|| {
                    g.gathers
                        .iter()
                        .find(|gather| gather.threads.iter().any(|t| *t == found.thread.id))
                })
                .flatten()
                .map(|gather| gather.line.as_str());
            ThreadView {
                place: place.clone(),
                question: &found.thread.question,
                status: match found.status {
                    ThreadStatus::Loose => "loose",
                    ThreadStatus::Tied => "tied",
                    ThreadStatus::GoneBy => "gone-by",
                },
                kept: found.tied.map(|_| found.thread.kept.as_str()),
                accounts,
                gather,
            }
        })
        .collect()
}

pub(crate) fn decision_views(state: &GameState) -> Vec<DecisionView> {
    graph::journal(state)
        .into_iter()
        .map(|(place, choice, unpicked)| DecisionView {
            place,
            choice,
            unpicked,
        })
        .collect()
}

pub(crate) fn bestiary_items(state: &GameState) -> Vec<BestiaryItemView> {
    ALL_SPECIES
        .iter()
        .map(|sp| {
            let e = state.bestiary.get(&sp.id);
            BestiaryItemView {
                id: sp.id,
                slug: sp.slug,
                name: sp.name,
                svg_file: sp.svg_file,
                stratum: sp.stratum,
                temperament: sp.temperament.name(),
                distinctive: sp.distinctive.name(),
                field_note: sp.field_note,
                seen: e.map(|x| x.seen).unwrap_or(false),
                befriended: e.map(|x| x.befriended).unwrap_or(false),
                defeated: e.map(|x| x.defeated).unwrap_or(false),
            }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn view_with<T, E, C, I, Bt, Bs, F, D, Th>(
    state: &GameState,
    world: &World,
    tiles: T,
    entities: E,
    party: C,
    sanctuary: C,
    items: I,
    beats: Bt,
    bestiary: Bs,
    flags: F,
    decisions: D,
    threads: Th,
) -> GameView<T, E, C, I, Bt, Bs, F, D, Th> {
    let map = world.map(&state.player.map_id);

    let key_items = state
        .player
        .key_items
        .iter()
        .map(|&k: &KeyItem| KeyItemView {
            name: k.name(),
            desc: k.desc(),
        })
        .collect();

    let dialogue = state.dialogue.as_ref().map(|d| {
        let speaker_svg = d
            .speaker_slug
            .as_deref()
            .and_then(|slug| crate::species::species_by_slug(slug))
            .map(|sp| sp.svg_file);
        let has_more = d.line_idx + 1 < d.lines.len();
        DialogueView {
            id: d.id.clone(),
            speaker: d.speaker.clone(),
            speaker_slug: d.speaker_slug.clone(),
            speaker_svg,
            text: d
                .lines
                .get(d.line_idx)
                .cloned()
                .unwrap_or_default(),
            has_more,
            choices: if has_more {
                Vec::new()
            } else {
                d.choices.iter().map(|c| c.label.clone()).collect()
            },
            choice_idx: d.choice_idx,
        }
    });

    let battle = state.battle.as_ref().map(|b| {
        let sp = species_by_id(b.enemy_id);
        let trust_needed = b.trust_needed();
        let ours = lead(state).map(|c| species_by_id(c.species_id).distinctive);
        BattleView {
            enemy_id: b.enemy_id,
            enemy_slug: sp.slug,
            enemy_name: b.enemy_name.clone(),
            enemy_svg: sp.svg_file,
            enemy_hp: b.enemy_hp,
            enemy_max_hp: b.enemy_max_hp,
            enemy_level: b.enemy_level,
            temperament: sp.temperament.name(),
            distinctive: sp.distinctive.name(),
            strikes: ours.map_or(Force::Even, |d| d.against(sp.distinctive)).key(),
            struck: ours.map_or(Force::Even, |d| sp.distinctive.against(d)).key(),
            trust: b.trust,
            trust_needed,
            inspected: b.inspected,
            preferred_acts: if b.inspected || state.has_key(KeyItem::FieldGlass) {
                vec![
                    sp.preferred_acts[0].name(),
                    sp.preferred_acts[1].name(),
                ]
            } else {
                Vec::new()
            },
            is_boss: b.is_boss,
            can_flee: b.can_flee,
            outcome: match b.outcome {
                BattleOutcome::Ongoing => "ongoing",
                BattleOutcome::WonFight => "won_fight",
                BattleOutcome::WonBefriend => "won_befriend",
                BattleOutcome::Fled => "fled",
                BattleOutcome::Defeated => "defeated",
                BattleOutcome::Parted => "parted",
            }
            ,
            log: b.log.clone(),
            can_speak: graph::can_speak(state),
        }
    });

    let available_actions = match state.mode {
        Mode::Title => vec!["Confirm (New Journey)".to_string()],
        Mode::Overworld => vec![
            "Move (Up/Down/Left/Right)".to_string(),
            "Confirm (Interact)".to_string(),
            "OpenMenu".to_string(),
        ],
        Mode::Dialogue => {
            if let Some(d) = &dialogue {
                if !d.choices.is_empty() {
                    d.choices.clone()
                } else {
                    vec!["Confirm".to_string()]
                }
            } else {
                vec!["Confirm".to_string()]
            }
        }
        Mode::Battle => {
            if let Some(b) = &state.battle {
                if b.outcome != BattleOutcome::Ongoing {
                    vec!["Confirm (Continue)".to_string()]
                } else {
                    let mut v = vec!["Fight".to_string()];
                    for a in ActKind::ALL {
                        v.push(format!("Act({})", a.name()));
                    }
                    v.push("Befriend".to_string());
                    if !folk::on_doorstep(state) {
                        v.push("Skill".to_string());
                    }
                    if graph::can_speak(state) {
                        v.push("Speak".to_string());
                    }
                    if b.can_flee {
                        v.push("Flee".to_string());
                    }
                    v
                }
            } else {
                Vec::new()
            }
        }
        Mode::Menu => vec!["MenuTab(0..3)".to_string(), "Cancel".to_string()],
        Mode::Victory => vec!["ContinueAfterVictory".to_string(), "NewGame".to_string()],
    };

    GameView {
        mode: match state.mode {
            Mode::Title => "title",
            Mode::Overworld => "overworld",
            Mode::Dialogue => "dialogue",
            Mode::Battle => "battle",
            Mode::Menu => "menu",
            Mode::Victory => "victory",
        }
        ,
        turn: state.turn,
        seed: state.seed,
        map: MapView {
            id: map.id.clone(),
            name: map.name.clone(),
            region: map.region.clone(),
            interior: map.interior,
            width: map.width,
            height: map.height,
            tiles,
            entities,
        },
        player_x: state.player.x,
        player_y: state.player.y,
        facing: state.player.facing.as_str(),
        hp: state.player.hp,
        max_hp: state.player.max_hp,
        sp: state.player.sp,
        max_sp: state.player.max_sp,
        level: state.player.level,
        xp: state.player.xp,
        xp_next: state.player.xp_for_next_level(),
        pebbles: state.player.pebbles,
        abilities: state
            .player
            .abilities
            .iter()
            .map(|a: &Ability| a.name())
            .collect(),
        chimes: state
            .player
            .chimes
            .iter()
            .map(|c: &Chime| c.name())
            .collect(),
        party,
        sanctuary,
        items,
        key_items,
        act: state.current_beat.act().into(),
        current_beat_index: state.current_beat.index(),
        current_beat_label: beat_line(state),
        beats_visited: state.visited_beats.len(),
        beats,
        seen_count: state.seen_count(),
        befriend_count: state.befriend_count(),
        total_species: ALL_SPECIES.len(),
        bestiary,
        dialogue,
        battle,
        menu_tab: state.menu_tab,
        menu_cursor: state.menu_cursor,
        toast: state.toast.clone(),
        ended_note: state.ended_note.clone(),
        battles_won_fight: state.battles_won_fight,
        battles_won_befriend: state.battles_won_befriend,
        trading_complete: state.has_flag("trading_complete"),
        flags,
        available_actions,
        endings_total: graph::graph().endings.len(),
        when: folk::now(state).map(folk::Now::name),
        hum: graph::hum(state),
        decisions,
        threads,
        ending: state
            .run
            .ending
            .as_deref()
            .and_then(|id| graph::graph().ending(id))
            .map(|e| {
                let mut lines = e.close.clone();
                // Each ending takes up what was tied, and leaves out, kindly,
                // what was not. Nothing is summed, and an empty page stays empty.
                if graph::threads(state).iter().any(|f| f.tied.is_some()) {
                    if !e.takes.is_empty() {
                        lines.push(e.takes.clone());
                    }
                }
                EndingView {
                    id: &e.id,
                    title: &e.title,
                    lines,
                    total: graph::graph().endings.len(),
                }
            }),
    }
}

/// Asks the real conversation code, without mutating `state`, whether it would offer more.
pub fn beckons(state: &GameState, npc_id: &str) -> bool {
    preview_npc_dialogue(state, npc_id).is_some_and(|(_, active)| active.is_some())
}
