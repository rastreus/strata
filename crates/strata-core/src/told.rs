//! What the game tells of a command, besides the view: what should be heard, and what
//! happened. Both are named here and performed by the shell. As text each is spelled as it
//! always was, `blip` or `talk:strix_npc`, and the browser reads them so.
use alloc::{string::String, vec::Vec};
use core::fmt;

use serde::{Serialize, Serializer};

use crate::state::BattleOutcome;

/// Something to be heard. The names are all there are, so a shell can have a sound for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Cue {
    Blip,
    Confirm,
    Cancel,
    Step,
    Door,
    Heal,
    Hit,
    Trust,
    Tame,
    Chime,
    Victory,
}

/// Something that happened, with who or what it happened to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    NewGame,
    /// The hour turned.
    Hour,
    Victory,
    Talk(String),
    Mark(&'static str),
    Decide(String),
    Chest(String),
    Warp(String),
    /// A wild meeting, by the creature's slug.
    Encounter(&'static str),
    /// A story battle, by its tag.
    BossBattle(&'static str),
    BattleEnd(BattleOutcome),
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Event::NewGame => f.write_str("new_game"),
            Event::Hour => f.write_str("hour"),
            Event::Victory => f.write_str("victory"),
            Event::Talk(who) => write!(f, "talk:{who}"),
            Event::Mark(hub) => write!(f, "mark:{hub}"),
            Event::Decide(id) => write!(f, "decide:{id}"),
            Event::Chest(id) => write!(f, "chest:{id}"),
            Event::Warp(map) => write!(f, "warp:{map}"),
            Event::Encounter(slug) => write!(f, "encounter:{slug}"),
            Event::BossBattle(tag) => write!(f, "boss_battle:{tag}"),
            Event::BattleEnd(how) => write!(f, "battle_end:{how:?}"),
        }
    }
}

impl Serialize for Event {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct StepResult {
    pub sounds: Vec<Cue>,
    pub events: Vec<Event>,
}
