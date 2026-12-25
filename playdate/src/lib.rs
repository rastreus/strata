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
mod game {
    use std::sync::Once;
    use strata_core::seam::{Command, Session};

    const BYTES: &[u8] = include_bytes!(concat!(env!("ART"), "/opening.bin"));
    #[repr(align(4))]
    struct Aligned([u8; BYTES.len()]);
    static LAND: Aligned = Aligned(*include_bytes!(concat!(env!("ART"), "/opening.bin")));
    const SCENE: u32 = include!(concat!(env!("ART"), "/opening.rs"));

    #[no_mangle]
    unsafe extern "C" fn update(_: *mut core::ffi::c_void) -> i32 {
        static FIRST: Once = Once::new();
        if FIRST.is_completed() {
            return 0;
        }
        FIRST.call_once(|| {
            let mut session = Session::new(42);
            session.tell(Command::NewGame);
            while session.glance().mode == "dialogue" {
                session.tell(Command::Confirm);
            }
            let view = session.glance();
            assert_eq!(view.map.id, "doorstep");
            // The first look is due north, four tenths of a tile back.
            let mut data = Vec::with_capacity(BYTES.len() / 4);
            data.extend(
                LAND.0
                    .chunks_exact(4)
                    .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
            );
            data[SCENE as usize / 4 + 1] = (view.player_x as f32 + 0.5).to_bits();
            data[SCENE as usize / 4 + 2] = (view.player_y as f32 + 0.9).to_bits();
            super::draw(data.as_ptr().cast(), SCENE);
        });
        1
    }
}
