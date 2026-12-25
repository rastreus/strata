//! The seam: all that a shell and the game say to each other. The laws are in PLAYDATE.md.
//!
//! The game calls nobody. A shell opens a [`Session`], tells it one [`Command`] at a time, and
//! asks for what it means to show. It names nothing of the core but what is in this module,
//! and `tests/seam.rs` holds it to that. The pilot, the walkthrough and the tests are
//! instruments and not shells. They open the `Game` itself and look inside.
use alloc::{string::String, vec::Vec};

use crate::folk;
use crate::view::{self, view_with};
use crate::Game;

pub use crate::battle::BattleAction;
pub use crate::json::ViewWriter;
pub use crate::kept::{Changed, Kept};
pub use crate::state::{ActKind, Dir, ItemKind, TendKind};
pub use crate::step::Command;
pub use crate::told::{Cue, Event, StepResult};
pub use crate::view::{
    BattleView, BeatView, BestiaryItemView, CompanionView, DecisionView, DialogueView, EndingView,
    GameView, ItemView, KeyItemView, MapEntityView, MapView, ThreadView,
};
pub use crate::world::TileKind;

/// The view without the parts that are asked for one at a time.
pub type Glance = GameView<(), (), (), (), (), (), (), (), ()>;

/// One journey, as a shell holds it.
pub struct Session(pub(crate) Game);

impl Session {
    /// A game at its title.
    pub fn new(seed: u64) -> Self {
        Self(Game::new(seed))
    }

    /// A game already in the village, past the island.
    pub fn ashore(seed: u64) -> Self {
        Self(Game::ashore(seed))
    }

    /// A journey from what `save` gave. If it cannot be opened the shell still has its old one.
    pub fn open(save: &str) -> Result<Self, String> {
        Game::from_save_json(save).map(Self)
    }

    /// The journey as text, for the shell to put away as it likes.
    pub fn save(&self) -> String {
        self.0.to_save_json()
    }

    /// The one way in. Gives back what should be heard and what happened.
    pub fn tell(&mut self, cmd: Command) -> StepResult {
        self.0.step(cmd)
    }

    /// The whole view, made afresh.
    pub fn view(&self) -> GameView {
        self.0.view()
    }

    /// Where things stand, without what is asked for below.
    pub fn glance(&self) -> Glance {
        view_with(&self.0.state, self.0.world, (), (), (), (), (), (), (), (), (), ())
    }

    /// Which of the parts below are new since `kept` was last shown them.
    pub fn changed(&self, kept: &mut Kept) -> Changed {
        kept.changed(&self.0.state, self.0.world)
    }

    /// The ground as it is today. Past the edge it is wall.
    pub fn tile(&self, x: i32, y: i32) -> TileKind {
        folk::tile(&self.0.state, self.map(), x, y)
    }

    /// Whether the traveller could stand there now. Somebody may be in the way.
    pub fn walkable(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_walkable(&self.0.state.player)
    }

    /// Everybody and everything on this map.
    pub fn entities(&self) -> Vec<MapEntityView> {
        view::entity_views(&self.0.state, self.0.world, self.map())
    }

    pub fn party(&self) -> Vec<CompanionView> {
        view::companion_views(&self.0.state.party)
    }

    pub fn sanctuary(&self) -> Vec<CompanionView> {
        view::companion_views(&self.0.state.sanctuary)
    }

    pub fn items(&self) -> Vec<ItemView> {
        view::item_views(&self.0.state)
    }

    pub fn beats(&self) -> Vec<BeatView> {
        view::beat_views(&self.0.state)
    }

    pub fn bestiary(&self) -> Vec<BestiaryItemView> {
        view::bestiary_items(&self.0.state)
    }

    pub fn flags(&self) -> impl Iterator<Item = &str> {
        self.0.state.flags.iter().map(String::as_str)
    }

    pub fn decisions(&self) -> Vec<DecisionView> {
        view::decision_views(&self.0.state)
    }

    pub fn threads(&self) -> Vec<ThreadView> {
        view::thread_views(&self.0.state, self.0.world)
    }

    fn map(&self) -> &'static crate::world::MapDef {
        self.0.world.map(&self.0.state.player.map_id)
    }
}
