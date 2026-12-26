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

/// The last country drawn, once more and as it was.
#[cfg(not(feature = "bench"))]
unsafe fn again() {
    present(core::ptr::addr_of!(picture::FRAME).cast());
}

#[cfg(feature = "measure")]
extern "C" {
    fn timer_us() -> u32;
}

#[cfg(feature = "measure")]
unsafe fn draw_timed(data: *const u8, scene: u32, passes: &mut [u32; 8]) {
    use picture::*;
    draw_begin(data, scene);
    let t0 = timer_us();
    draw_mix();
    let t1 = timer_us();
    draw_ground();
    let t2 = timer_us();
    draw_blocks();
    let t3 = timer_us();
    draw_stands();
    let t4 = timer_us();
    draw_outline();
    let t5 = timer_us();
    draw_develop();
    let t6 = timer_us();
    draw_figures();
    let t7 = timer_us();
    present(core::ptr::addr_of!(FRAME).cast());
    let t8 = timer_us();
    passes[0] = t1.wrapping_sub(t0);
    passes[1] = t2.wrapping_sub(t1);
    passes[2] = t3.wrapping_sub(t2);
    passes[3] = t4.wrapping_sub(t3);
    passes[4] = t5.wrapping_sub(t4);
    passes[5] = t6.wrapping_sub(t5);
    passes[6] = t7.wrapping_sub(t6);
    passes[7] = t8.wrapping_sub(t7);
}

#[cfg(feature = "bench")]
mod bench;

#[cfg(not(feature = "bench"))]
mod game;
#[cfg(not(feature = "bench"))]
mod land;
#[cfg(target_os = "none")]
mod sys;
