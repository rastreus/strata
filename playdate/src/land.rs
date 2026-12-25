use core::f32::consts::PI;
use strata_core::seam::{Glance, MapEntityView};

include!(concat!(env!("ART"), "/opening.rs"));
const BYTES: &[u8] = include_bytes!(concat!(env!("ART"), "/opening.bin"));
#[repr(align(4))]
struct Aligned([u8; BYTES.len()]);
static mut LAND: Aligned = Aligned(*include_bytes!(concat!(env!("ART"), "/opening.bin")));

extern "C" {
    fn sinf(x: f32) -> f32;
    fn cosf(x: f32) -> f32;
    fn atan2f(y: f32, x: f32) -> f32;
    fn portrait(bits: *const u32, n: i32, x: i32, y: i32);
}

pub fn face(slug: &str, x: i32, y: i32) {
    if let Some(&(_, _, offset)) = ACTORS.iter().find(|a| a.0 == slug) {
        unsafe {
            let base = core::ptr::addr_of!(LAND.0).cast::<u32>();
            let f = base.add(offset / 4);
            portrait(base.add(*f.add(5) as usize / 4), *f.add(4) as i32, x, y);
        }
    }
}

fn axis(x: f32) -> f32 {
    if x.abs() < 0.000001 {
        0.0
    } else {
        x
    }
}

// The SDK owns one update thread. Only this call writes the scene, and
// draw consumes it synchronously. No file or save supplies any offsets.
unsafe fn prepare(v: &Glance, actors: &[MapEntityView], px: f32, py: f32, degrees: f32) -> *const u8 {
    let data = core::slice::from_raw_parts_mut(
        core::ptr::addr_of_mut!(LAND.0).cast::<u32>(),
        BYTES.len() / 4,
    );
    let yaw = degrees * (PI / 180.0);
    let (fx, fy) = (axis(sinf(yaw)), axis(-cosf(yaw)));
    let x = px + 0.5 - 0.4 * fx;
    let y = py + 0.5 - 0.4 * fy;
    data[SCENE + 1..SCENE + 10]
        .copy_from_slice(&[x, y, yaw, fx, fy, -fy, fx, 58.0, 1.7].map(f32::to_bits));
    let word = |i: usize| data[SCENE + i] as usize / 4;
    let (world, stands, figures, busy) = (word(0), word(10), word(12), word(14));
    let cols = data[world] as usize;
    let rows = data[world + 1] as usize;
    data[busy..busy + (cols * rows).div_ceil(32)].fill(0);
    let mut occupy = |x: i32, y: i32| {
        if (0..cols as i32 - 32).contains(&x) && (0..rows as i32 - 32).contains(&y) {
            let tile = (y as usize + 16) * cols + x as usize + 16;
            data[busy + tile / 32] |= 1 << (tile % 32);
        }
    };
    occupy(v.player_x, v.player_y);
    for a in actors.iter().filter(|a| a.active && a.kind == "npc") {
        occupy(a.x, a.y);
    }
    let mut count = 0;
    for &(slug, shadow, views) in ACTORS {
        let Some(a) = actors.iter().find(|a| a.active && a.slug == Some(slug)) else {
            continue;
        };
        data.copy_within(shadow / 4..shadow / 4 + 14, stands + 14 * (FIXED + count));
        // The tables have an actor where the opening first puts it, and it may since have moved.
        let was = |i: usize| f32::from_bits(data[views / 4 + i]);
        let on = [
            was(0) + (a.x - was(0) as i32) as f32,
            was(1) + (a.y - was(1) as i32) as f32,
        ];
        let (dx, dy) = (x - on[0], y - on[1]);
        for (i, at) in on.into_iter().enumerate() {
            data[stands + 14 * (FIXED + count) + i] = at.to_bits();
        }
        let near = v.player_x.abs_diff(a.x) + v.player_y.abs_diff(a.y) <= 2;
        let side = if near {
            0
        } else {
            (((atan2f(dx, -dy) - PI) * 24.0 / PI + 96.5) as usize) % 48
        };
        let src = views / 4 + side * 7;
        let depth = -(dx * fx + dy * fy);
        let mut dst = figures + count * 7;
        while dst > figures {
            let px = f32::from_bits(data[dst - 7]) - x;
            let py = f32::from_bits(data[dst - 6]) - y;
            if px * fx + py * fy >= depth {
                break;
            }
            data.copy_within(dst - 7..dst, dst);
            dst -= 7;
        }
        data.copy_within(src..src + 7, dst);
        data[dst] = on[0].to_bits();
        data[dst + 1] = on[1].to_bits();
        count += 1;
    }
    data[SCENE + 11] = (FIXED + count) as u32;
    data[SCENE + 13] = count as u32;
    data.as_ptr().cast()
}

pub unsafe fn show(v: &Glance, actors: &[MapEntityView], degrees: f32) {
    let ptr = prepare(v, actors, v.player_x as f32, v.player_y as f32, degrees);
    crate::draw(ptr, (SCENE * 4) as u32);
}

#[cfg(feature = "measure")]
pub unsafe fn show_measured(
    v: &Glance,
    actors: &[MapEntityView],
    px: f32,
    py: f32,
    degrees: f32,
    prep_us: &mut u32,
    passes: &mut [u32; 8],
) {
    let t0 = crate::timer_us();
    let ptr = prepare(v, actors, px, py, degrees);
    let t1 = crate::timer_us();
    *prep_us = t1.wrapping_sub(t0);
    crate::draw_timed(ptr, (SCENE * 4) as u32, passes);
}
