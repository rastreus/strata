//! The view as text, for a shell that is not Rust. The browser reads it after every command.
//! Nothing else in the core knows that the view can be written down.
use alloc::string::String;

use serde::Serialize;

use crate::kept::Kept;
use crate::seam::Session;
use crate::state::GameState;
use crate::view::*;
use crate::world::World;
use crate::Game;

/// Each part of the view that is kept has its JSON kept with it, and spliced into the rest.
#[derive(Default)]
pub struct ViewWriter {
    kept: Kept,
    tiles: String,
    entities: String,
    party: String,
    sanctuary: String,
    items: String,
    beats: String,
    bestiary: String,
    flags: String,
    decisions: String,
    threads: String,
}

/// Holds each kept part's place. JSON leaves DEL as it is, so it can be found by its byte.
const PLACE: &str = "\u{7f}";

impl ViewWriter {
    /// Exactly what `Game::view_json` returns, written into a reused buffer.
    pub fn write_json(&mut self, state: &GameState, world: &'static World, out: &mut String) {
        let new = self.kept.changed(state, world);
        let map = world.map(&state.player.map_id);
        if new.tiles {
            self.tiles = to_json(&tile_rows(state, map));
        }
        if new.party {
            self.party = to_json(&companion_views(&state.party));
        }
        if new.sanctuary {
            self.sanctuary = to_json(&companion_views(&state.sanctuary));
        }
        if new.items {
            self.items = to_json(&item_views(state));
        }
        if new.beats {
            self.beats = to_json(&beat_views(state));
        }
        if new.bestiary {
            self.bestiary = to_json(&bestiary_items(state));
        }
        if new.flags {
            self.flags = to_json(&state.flags);
        }
        if new.entities {
            self.entities = to_json(&entity_views(state, world, map));
        }
        if new.decisions {
            self.decisions = to_json(&decision_views(state));
        }
        if new.threads {
            self.threads = to_json(&thread_views(state, world));
        }

        let json = to_json(&view_with(
            state, world, PLACE, PLACE, PLACE, PLACE, PLACE, PLACE, PLACE, PLACE, PLACE, PLACE,
        ));

        let slots = [
            ("\"tiles\":\"", self.tiles.as_str()),
            ("\"entities\":\"", self.entities.as_str()),
            ("\"party\":\"", self.party.as_str()),
            ("\"sanctuary\":\"", self.sanctuary.as_str()),
            ("\"items\":\"", self.items.as_str()),
            ("\"beats\":\"", self.beats.as_str()),
            ("\"bestiary\":\"", self.bestiary.as_str()),
            ("\"flags\":\"", self.flags.as_str()),
            ("\"decisions\":\"", self.decisions.as_str()),
            ("\"threads\":\"", self.threads.as_str()),
        ];

        let total: usize = json.len() + slots.iter().map(|(_, v)| v.len()).sum::<usize>();
        out.clear();
        if out.capacity() < total {
            out.reserve(total - out.len());
        }
        let bytes = json.as_bytes();
        let mut pos = 0;
        for (key, value) in slots {
            // A save can carry any text, but never this key: its quotes would be escaped.
            let mut scan = pos;
            let at = loop {
                let off = bytes[scan..]
                    .iter()
                    .position(|&b| b == 0x7f)
                    .expect("a view has every kept section");
                let hit = scan + off;
                if bytes[pos..hit].ends_with(key.as_bytes()) {
                    break hit;
                }
                scan = hit + 1;
            };
            // Plain copies: replace_range goes byte by byte when built for size.
            out.push_str(&json[pos..at - 1]);
            out.push_str(value);
            pos = at + 2;
        }
        out.push_str(&json[pos..]);
    }

    /// The same, for a shell, which has only the seam.
    pub fn write(&mut self, game: &Session, out: &mut String) {
        self.write_json(&game.0.state, game.0.world, out);
    }

    /// Exactly what `Game::view_json` returns.
    pub fn json(&mut self, state: &GameState, world: &'static World) -> String {
        let mut whole = String::new();
        self.write_json(state, world, &mut whole);
        whole
    }
}

fn to_json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("a view is always JSON")
}

impl Game {
    /// The whole view, written afresh.
    pub fn view_json(&self) -> String {
        to_json(&self.view())
    }
}
