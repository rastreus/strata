//! A shell for nobody to play: what a Playdate would ask of the game and of its picture, built
//! for the console's own processor so that perf/playdate.py can count what each asking costs.
//! It knows the game by the seam alone, as `tests/seam.rs` checks.
#![no_std]
#![no_main]
extern crate alloc;

mod heap;
mod picture;

use alloc::{string::String, vec::Vec};
use strata_core::seam::{
    BeatView, BestiaryItemView, Changed, Command, CompanionView, DecisionView, Glance, ItemView,
    Kept, MapEntityView, Session, StepResult, ThreadView,
};

/// What a shell keeps to hand: the game, what it has shown, and the view it shows it from.
#[derive(Default)]
struct Shell {
    game: Option<Session>,
    kept: Kept,
    changed: Changed,
    said: StepResult,
    now: Option<Glance>,
    entities: Vec<MapEntityView>,
    party: Vec<CompanionView>,
    sanctuary: Vec<CompanionView>,
    items: Vec<ItemView>,
    beats: Vec<BeatView>,
    bestiary: Vec<BestiaryItemView>,
    decisions: Vec<DecisionView>,
    threads: Vec<ThreadView>,
    save: String,
    command: Option<Command>,
}

static mut SHELL: Option<Shell> = None;

#[allow(static_mut_refs)]
fn shell() -> &'static mut Shell {
    // One thread, and no call into here from inside another.
    unsafe { SHELL.get_or_insert_with(Shell::default) }
}
fn game() -> &'static mut Session {
    shell().game.as_mut().unwrap()
}

#[no_mangle]
extern "C" fn probe_start(seed: u32) {
    shell().game = Some(Session::new(seed.into()));
}
/// Read a command from its text. Nobody counts this: a console has buttons.
#[no_mangle]
unsafe extern "C" fn probe_command(text: *const u8, len: usize) {
    heap::aside(true);
    let text = core::slice::from_raw_parts(text, len);
    shell().command = Some(serde_json::from_slice(text).unwrap());
    heap::aside(false);
}
#[no_mangle]
extern "C" fn probe_tell() {
    let s = shell();
    s.said = game().tell(s.command.take().unwrap());
}
#[no_mangle]
extern "C" fn probe_changed() {
    let s = shell();
    s.changed = game().changed(&mut s.kept);
}
#[no_mangle]
extern "C" fn probe_glance() {
    shell().now = Some(game().glance());
}
/// Everybody on the map, if anything about them is new.
#[no_mangle]
extern "C" fn probe_entities() {
    let s = shell();
    if s.changed.entities {
        s.entities = game().entities();
    }
}
/// Every other part that is new. A real shell would leave most of these until a page of them
/// is opened, so this is the most a turn can ask.
#[no_mangle]
extern "C" fn probe_parts() {
    let (s, g) = (shell(), game());
    let new = &s.changed;
    if new.party { s.party = g.party(); }
    if new.sanctuary { s.sanctuary = g.sanctuary(); }
    if new.items { s.items = g.items(); }
    if new.beats { s.beats = g.beats(); }
    if new.bestiary { s.bestiary = g.bestiary(); }
    if new.decisions { s.decisions = g.decisions(); }
    if new.threads { s.threads = g.threads(); }
}
#[no_mangle]
extern "C" fn probe_save() -> usize {
    shell().save = game().save();
    shell().save.len()
}
#[no_mangle]
extern "C" fn probe_save_text() -> *const u8 {
    shell().save.as_ptr()
}
/// Put the save away. The console would have written it to a file.
#[no_mangle]
extern "C" fn probe_saved() {
    shell().save = String::new();
}
#[no_mangle]
extern "C" fn probe_open() {
    let s = shell();
    s.game = Some(Session::open(&s.save).unwrap());
}
/// Let go of the game and keep what the shell has shown of it, to tell the two apart.
#[no_mangle]
extern "C" fn probe_put_down() {
    shell().game = None;
}
/// Drop everything a journey holds. What is left of the heap is the world and the graph.
#[no_mangle]
extern "C" fn probe_forget() {
    unsafe { SHELL = None }
}

/// Nothing in here calls these. The harness does, by name, and the linker has to be told so.
#[used]
#[link_section = ".keep"]
static CALLED: [unsafe extern "C" fn(); 21] = unsafe {
    use core::mem::transmute as f;
    [
        f(probe_start as *const ()), f(probe_command as *const ()), f(probe_tell as *const ()),
        f(probe_changed as *const ()), f(probe_glance as *const ()), f(probe_entities as *const ()),
        f(probe_parts as *const ()), f(probe_save as *const ()), f(probe_save_text as *const ()),
        f(probe_saved as *const ()), f(probe_open as *const ()), f(probe_forget as *const ()),
        f(probe_put_down as *const ()),
        f(picture::draw_begin as *const ()), f(picture::draw_mix as *const ()),
        f(picture::draw_ground as *const ()), f(picture::draw_blocks as *const ()),
        f(picture::draw_stands as *const ()), f(picture::draw_outline as *const ()),
        f(picture::draw_develop as *const ()), f(picture::draw_figures as *const ()),
    ]
};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    // An instruction no processor has, so the harness stops here and says where.
    unsafe { core::arch::asm!("udf #0", options(noreturn)) }
}
