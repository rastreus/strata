//! What a shell has already seen of the view, so that it need only look again at what changed.
//! Most of the view changes rarely. Each part is held here by what it is made of, never by
//! what it says, and compared after a command.
use alloc::{collections::BTreeSet, string::String, vec::Vec};

use crate::folk;
use crate::graph;
use crate::state::{Companion, Decision, GameState, Heard, ItemKind, MarkState, Mood};
use crate::view::beat_line;
use crate::world::World;

/// The parts of the view that have changed since the shell last asked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Changed {
    pub tiles: bool,
    pub entities: bool,
    pub party: bool,
    pub sanctuary: bool,
    pub items: bool,
    pub beats: bool,
    pub bestiary: bool,
    pub flags: bool,
    pub decisions: bool,
    pub threads: bool,
}

fn roads_mask(c: &Companion) -> u8 {
    let mut mask = 0u8;
    for &r in &c.roads {
        mask |= 1u8 << (r as u8);
    }
    mask
}

struct CompanionKey {
    species_id: u8,
    level: u32,
    bond_xp: u32,
    hp: i32,
    max_hp: i32,
    mood: Mood,
    lessons: [u32; 3],
    roads: u8,
    met_in: String,
}

impl CompanionKey {
    fn from(c: &Companion) -> Self {
        Self {
            species_id: c.species_id,
            level: c.level,
            bond_xp: c.bond_xp,
            hp: c.hp,
            max_hp: c.max_hp,
            mood: c.mood,
            lessons: c.lessons,
            roads: roads_mask(c),
            met_in: c.met_in.clone(),
        }
    }

    fn matches(&self, c: &Companion) -> bool {
        self.species_id == c.species_id
            && self.level == c.level
            && self.bond_xp == c.bond_xp
            && self.hp == c.hp
            && self.max_hp == c.max_hp
            && self.mood == c.mood
            && self.lessons == c.lessons
            && self.roads == roads_mask(c)
            && self.met_in == c.met_in
    }
}

fn companions_match(cached: Option<&[CompanionKey]>, live: &[Companion]) -> bool {
    cached.is_some_and(|k| k.len() == live.len() && k.iter().zip(live).all(|(a, b)| a.matches(b)))
}

struct EntitiesKey {
    seed: u64,
    pebbles: u32,
    fights: u32,
    chimes: u8,
    keys: u16,
    tallies: [i32; 5],
    kith: Vec<u8>,
    echo: Option<String>,
    closed: Vec<String>,
    standing: Vec<(String, i32)>,
    marks: Vec<MarkState>,
    scene: (Option<folk::Now>, u8, Option<(i32, i32)>),
}

impl EntitiesKey {
    fn chimes_mask(state: &GameState) -> u8 {
        let mut m = 0u8;
        for &c in &state.player.chimes {
            m |= 1u8 << (c as u8);
        }
        m
    }

    fn keys_mask(state: &GameState) -> u16 {
        let mut m = 0u16;
        for &k in &state.player.key_items {
            m |= 1u16 << (k as u16);
        }
        m
    }

    fn tallies(state: &GameState) -> [i32; 5] {
        graph::Lean::ALL.map(|l| graph::tally(state, l))
    }

    fn from(state: &GameState) -> Self {
        Self {
            seed: state.seed,
            pebbles: state.player.pebbles,
            fights: state.battles_won_fight,
            chimes: Self::chimes_mask(state),
            keys: Self::keys_mask(state),
            tallies: Self::tallies(state),
            kith: state.run.kith.clone(),
            echo: state.run.echo.clone(),
            closed: state.run.closed.iter().cloned().collect(),
            standing: state
                .run
                .standing
                .iter()
                .map(|(k, &v)| (k.clone(), v))
                .collect(),
            marks: state.run.marks.clone(),
            scene: folk::scene(state),
        }
    }

    fn matches(&self, state: &GameState) -> bool {
        self.seed == state.seed
            && self.pebbles == state.player.pebbles
            && self.fights == state.battles_won_fight
            && self.chimes == Self::chimes_mask(state)
            && self.keys == Self::keys_mask(state)
            && self.tallies == Self::tallies(state)
            && self.kith == state.run.kith
            && self.echo == state.run.echo
            && self.closed.len() == state.run.closed.len()
            && self.closed.iter().eq(state.run.closed.iter())
            && self.standing.len() == state.run.standing.len()
            && self
                .standing
                .iter()
                .zip(state.run.standing.iter())
                .all(|((ak, av), (bk, bv))| ak == bk && av == bv)
            && self.marks == state.run.marks
            && self.scene == folk::scene(state)
    }
}

#[derive(Default)]
pub struct Kept {
    tiles: Option<(String, usize, usize, u8)>,
    entities: Option<EntitiesKey>,
    party: Option<Vec<CompanionKey>>,
    sanctuary: Option<Vec<CompanionKey>>,
    items: Option<[u32; 4]>,
    beats: Option<(u8, u16, &'static str)>,
    bestiary: Option<[u8; 64]>,
    flags: Option<Vec<String>>,
    decisions: Option<Vec<Decision>>,
    threads: Option<(u64, BTreeSet<String>, Vec<Heard>, u8)>,
}

impl Kept {
    /// What is new since the last time this was asked. Another game may have taken the old one's
    /// place in between.
    pub(crate) fn changed(&mut self, state: &GameState, world: &World) -> Changed {
        let mut new = Changed::default();
        let map = world.map(&state.player.map_id);
        let tptr = map.tiles.as_ptr() as usize;
        let tlen = map.tiles.len();
        new.tiles = self
            .tiles
            .as_ref()
            .is_none_or(|(id, p, l, laid)| id != &map.id || *p != tptr || *l != tlen || *laid != state.run.planks);
        if new.tiles {
            self.tiles = Some((map.id.clone(), tptr, tlen, state.run.planks));
        }

        new.party = !companions_match(self.party.as_deref(), &state.party);
        if new.party {
            self.party = Some(state.party.iter().map(CompanionKey::from).collect());
        }

        new.sanctuary = !companions_match(self.sanctuary.as_deref(), &state.sanctuary);
        if new.sanctuary {
            self.sanctuary = Some(state.sanctuary.iter().map(CompanionKey::from).collect());
        }

        let counts = ItemKind::ALL.map(|it| state.item_count(it));
        new.items = self.items != Some(counts);
        self.items = Some(counts);

        let mut beat_mask = 0u16;
        for &b in &state.visited_beats {
            beat_mask |= 1u16 << b.index();
        }
        let beats = (state.current_beat.index(), beat_mask, beat_line(state));
        new.beats = self.beats != Some(beats);
        self.beats = Some(beats);

        let mut marks = [0u8; 64];
        for (&id, e) in &state.bestiary {
            if let Some(slot) = marks.get_mut(id as usize) {
                *slot = e.seen as u8 | (e.befriended as u8) << 1 | (e.defeated as u8) << 2;
            }
        }
        new.bestiary = self.bestiary != Some(marks);
        self.bestiary = Some(marks);

        new.flags = self
            .flags
            .as_deref()
            .is_none_or(|k| k.len() != state.flags.len() || !k.iter().eq(state.flags.iter()));
        if new.flags {
            self.flags = Some(state.flags.iter().cloned().collect());
        }

        new.entities = new.tiles
            || new.party
            || new.items
            || new.bestiary
            || new.flags
            || self.entities.as_ref().is_none_or(|k| !k.matches(state));
        if new.entities {
            self.entities = Some(EntitiesKey::from(state));
        }

        new.decisions = self.decisions.as_deref() != Some(state.run.decisions.as_slice());
        if new.decisions {
            self.decisions = Some(state.run.decisions.clone());
        }

        // Threads share the decisions key. A closed keeper, a different deal,
        // something said, or the stair opening (which gathers the threads) can
        // also change the page without a single decision.
        new.threads = new.decisions || self.threads.as_ref().is_none_or(|(seed, closed, heard, act)| {
            *seed != state.seed
                || *closed != state.run.closed
                || *heard != state.run.heard
                || *act != state.current_beat.act_number()
        });
        if new.threads {
            self.threads = Some((
                state.seed,
                state.run.closed.clone(),
                state.run.heard.clone(),
                state.current_beat.act_number(),
            ));
        }
        new
    }
}
