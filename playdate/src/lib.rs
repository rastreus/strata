#![cfg_attr(target_os = "none", no_std)]
extern crate alloc;
#[path = "../../perf/playdate/src/picture.rs"]
mod picture;

extern "C" {
    fn present(frame: *const u8);
}

// The SDK calls update on a single thread. The renderer owns its scratch and
// FRAME only during this call. Its offsets refer to the aligned build tables.
unsafe fn draw(data: *const u8, scene: u32) {
    use picture::*;
    draw_begin(data, scene);
    draw_mix();
    draw_ground();
    draw_blocks();
    draw_stands();
    draw_outline();
    draw_develop();
    draw_figures();
    present(core::ptr::addr_of!(FRAME).cast());
}

#[cfg(feature = "bench")]
mod bench;

#[cfg(not(feature = "bench"))]
mod game;
#[cfg(not(feature = "bench"))]
mod land;
#[cfg(target_os = "none")]
mod sys;
