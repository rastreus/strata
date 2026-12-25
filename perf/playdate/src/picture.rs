//! The country as web/strata-country.js draws it, pass for pass, for 400 by 240 and in single
//! precision. perf/playdate/scenes.mjs lays out what it reads, and has the web's own renderer
//! take each picture too, so that a fast wrong answer cannot pass for a fast one.
//!
//! The probe and the Playdate shell share these passes.
use core::ptr::addr_of_mut;

const WIDE: usize = 200;
const HIGH: usize = 120;
const CELLS: usize = WIDE * HIGH;
const REACH: f32 = 100.0;
const EYE: f32 = 0.55;
const FAR: f32 = 14.0;
const NEAR: f32 = 0.08;
const PAD: i32 = 16;
const NEAR_STEP: f32 = 1.0 / 90.0;
const BANDS: [f32; 3] = [3.2, 6.5, 10.5];
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
const STRIDE: usize = 52;

const PAPER: u8 = 20;
const INK: u8 = 21;
const WARM: u8 = 22;
const WATER: u8 = 23;
const NONE: u8 = 255;

static mut TONE: [u8; CELLS] = [0; CELLS];
static mut DEEP: [f32; CELLS] = [0.0; CELLS];
static mut KIND: [u8; CELLS] = [0; CELLS];
static mut THIN: [u8; 4 * 32] = [0; 4 * 32];
static mut FACES: [u8; 4 * 4 * 32] = [0; 4 * 4 * 32];
/// As the console has it: 52 bytes to a row, the left pixel the high bit, and 1 for paper.
#[no_mangle]
pub static mut FRAME: [u8; STRIDE * 240] = [0; STRIDE * 240];

/* ---------- What scenes.mjs lays out. Every `u32` that points is counted from its start. ---------- */
#[repr(C)]
struct World {
    cols: i32, rows: i32,
    inside: u32, room: u32, // 1 the glass room, 2 the vault
    ceiling: f32, top: f32,
    air: f32, sky: u32,
    tide: [f32; 3],
    wood: u32,              // the skin of a deep wood
    block: u32,             // f32 to a tile
    skin: u32,              // u8 to a tile
    floor: u32,             // u16 to a tile
    bed: u32,               // u8 to a tile
    first: u32,             // u16 to a tile, and one more
    stands: u32,
    skins: u32,             // u32 to a skin: 256 by 128, 64 by 32, 16 by 8
    plots: u32,             // u32 to a plot: 64, 16, 4 and 1 square
    cuts: u32,              // u32 to each side of each model
    paints: u32,            // u32 to each painted span
}
#[repr(C)]
struct Stand {
    x: f32, y: f32, lift: f32, size: f32, shade: f32, sway: f32,
    ends: [f32; 4], low: f32, high: f32,
    model: u16, side: u8, crop: u8,
    span: u8, reads: u8, bare: u8, _pad: u8, // `bare` is a shade with nothing standing in it
}
#[repr(C)]
struct Cut { thin: u32, grain: [Grain; 3] }
#[repr(C)]
struct Grain { wide: u32, high: u32, tone: u32, near: u32 }
#[repr(C)]
struct Eye { x: f32, y: f32, yaw: f32, fx: f32, fy: f32, rx: f32, ry: f32, level: f32 }
#[repr(C)]
struct Figure { x: f32, y: f32, up: f32, foot: f32, n: u32, ink: u32, all: u32 }
#[repr(C)]
struct Scene {
    world: u32, eye: Eye, time: f32,
    extras: u32, extra_count: u32,
    figures: u32, figure_count: u32,
    busy: u32,              // a bit to a tile
    barred: u32, barred_count: u32, barred_skin: u32,
}

static mut DATA: *const u8 = core::ptr::null();
static mut SCENE: *const Scene = core::ptr::null();

unsafe fn at<T>(offset: u32) -> *const T {
    DATA.add(offset as usize) as *const T
}

/* ---------- Numbers ---------- */
fn floor(x: f32) -> i32 {
    let n = x as i32;
    if n as f32 > x { n - 1 } else { n }
}
fn ceil(x: f32) -> i32 { -floor(-x) }
fn round(x: f32) -> i32 { floor(x + 0.5) }
fn abs(x: f32) -> f32 { f32::from_bits(x.to_bits() & 0x7fff_ffff) }
#[cfg(not(target_arch = "arm"))]
fn sqrt(x: f32) -> f32 { x.sqrt() }
#[cfg(target_arch = "arm")]
fn sqrt(x: f32) -> f32 {
    let out: f32;
    unsafe { core::arch::asm!("vsqrt.f32 {}, {}", out(sreg) out, in(sreg) x, options(pure, nomem, nostack)) };
    out
}
fn sin(x: f32) -> f32 {
    use core::f32::consts::{FRAC_1_PI, PI};
    let n = round(x * FRAC_1_PI);
    let r = x - n as f32 * PI;
    let s = r * r;
    let y = r * (1.0 + s * (-1.0 / 6.0 + s * (1.0 / 120.0 - s / 5040.0)));
    if n & 1 == 0 { y } else { -y }
}
fn atan2(y: f32, x: f32) -> f32 {
    use core::f32::consts::{FRAC_PI_2, PI};
    let (a, b) = (abs(x), abs(y));
    let (low, high) = if a < b { (a, b) } else { (b, a) };
    if high == 0.0 { return 0.0; }
    let z = low / high;
    let s = z * z;
    let mut r = z * (0.999_866 + s * (-0.330_299_5 + s * (0.180_141 + s * (-0.085_165_6 + s * 0.020_835_1))));
    if a < b { r = FRAC_PI_2 - r; }
    if x < 0.0 { r = PI - r; }
    if y < 0.0 { -r } else { r }
}
fn hash(x: i32, y: i32) -> u32 {
    let mut h = (x.wrapping_mul(73856093) ^ y.wrapping_mul(19349663)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1540483477);
    h ^ (h >> 15)
}

/* ---------- The lens and the lamp ---------- */
impl Eye {
    fn ahead(&self, x: f32, y: f32) -> f32 { (x - self.x) * self.fx + (y - self.y) * self.fy }
    fn aside(&self, x: f32, y: f32) -> f32 { (x - self.x) * self.rx + (y - self.y) * self.ry }
    fn row(&self, height: f32, depth: f32) -> f32 { self.level + REACH * (EYE - height) / depth }
    fn shade(&self, nx: f32, ny: f32) -> f32 {
        let right = nx * self.rx + ny * self.ry;
        let toward = -(nx * self.fx + ny * self.fy);
        9.0 - 16.0 * (right * -0.6 + toward * 0.5).max(0.0)
    }
}
fn column(side: f32, depth: f32) -> f32 { WIDE as f32 / 2.0 + REACH * side / depth }
fn band_of(depth: f32) -> usize {
    if depth < BANDS[0] { 0 } else if depth < BANDS[1] { 1 } else if depth < BANDS[2] { 2 } else { 3 }
}
fn thinned(tone: f32, band: usize, air: f32) -> u8 {
    let kept = [1.0, 0.75, 0.5, 0.25][band];
    (4 * round((tone * kept + air * (1.0 - kept)) / 4.0)) as u8
}

/* ---------- The passes ---------- */
#[no_mangle]
pub unsafe extern "C" fn draw_begin(data: *const u8, scene: u32) {
    DATA = data;
    SCENE = at(scene);
}

#[no_mangle]
pub unsafe extern "C" fn draw_mix() {
    let scene = &*SCENE;
    let world = &*at::<World>(scene.world);
    let (eye, thin, faces) = (&scene.eye, &mut *addr_of_mut!(THIN), &mut *addr_of_mut!(FACES));
    let shades = [eye.shade(0.0, -1.0), eye.shade(1.0, 0.0), eye.shade(0.0, 1.0), eye.shade(-1.0, 0.0)];
    for band in 0..4 {
        for t in 0..32u8 {
            let plain = match t { 0..=16 => t, PAPER => 0, WATER => 4, _ => 16 };
            let i = band * 32 + t as usize;
            thin[i] = if t == WARM && band < 2 { WARM } else { thinned(plain as f32, band, world.air) };
            for side in 0..4 {
                faces[side * 128 + i] = if t <= 16 {
                    thinned((t as f32 + shades[side]).clamp(0.0, 16.0), band, world.air)
                } else {
                    thin[i]
                };
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn draw_ground() {
    let scene = &*SCENE;
    let world = &*at::<World>(scene.world);
    let eye = &scene.eye;
    let (tone, deep) = (addr_of_mut!(TONE) as *mut u8, addr_of_mut!(DEEP) as *mut f32);
    let thin = addr_of_mut!(THIN) as *const u8;
    (*addr_of_mut!(KIND)).fill(0);
    let level = ceil(eye.level).clamp(0, HIGH as i32) as usize;
    (&mut *addr_of_mut!(TONE))[..level * WIDE].fill(world.sky as u8);
    (&mut *addr_of_mut!(DEEP))[..level * WIDE].fill(1e9);
    let half = WIDE as f32 / 2.0 - 0.5;
    if world.inside != 0 {
        for y in 0..level {
            let up = REACH * (world.ceiling - EYE) / (eye.level - y as f32 - 0.5);
            if up > FAR { break; }
            let fade = thin.add(band_of(up) * 32);
            let step = up / REACH;
            let mut bx = eye.x + eye.fx * up - eye.rx * half * step;
            let mut by = eye.y + eye.fy * up - eye.ry * half * step;
            for i in y * WIDE..(y + 1) * WIDE {
                *deep.add(i) = up;
                let (rib, joint) = (by - floor(by) as f32, bx - floor(bx) as f32);
                let beam = match world.room {
                    1 => rib < 0.05 || joint < 0.05,
                    2 => abs(rib - joint) < 0.09 || abs(1.0 - rib - joint) < 0.09,
                    _ => rib < 0.12 || bx - 3.0 * floor(bx / 3.0) as f32 <= 0.14,
                };
                *tone.add(i) = *fade.add(if beam { 14 } else { [2, 0, 6][world.room as usize] });
                bx += eye.rx * step;
                by += eye.ry * step;
            }
        }
    }
    let clock = scene.time * world.tide[2];
    let (floors, plots) = (at::<u16>(world.floor), at::<u32>(world.plots));
    for y in level..HIGH {
        let d = REACH * EYE / (y as f32 + 0.5 - eye.level);
        let from = y * WIDE;
        if !(d > 0.0) || d > FAR {
            (&mut *addr_of_mut!(TONE))[from..from + WIDE].fill(*thin.add(3 * 32 + 3));
            (&mut *addr_of_mut!(DEEP))[from..from + WIDE].fill(if d > 0.0 { d } else { 1e6 });
            continue;
        }
        (&mut *addr_of_mut!(DEEP))[from..from + WIDE].fill(d);
        let grain = if d < 1.8 { 0 } else if d < 4.0 { 1 } else if d < 7.5 { 2 } else { 3 };
        let skip = [0, 4096, 4096 + 256, 4096 + 256 + 16][grain];
        let shift = 6 - 2 * grain;
        let (fine, last) = ((64 >> (2 * grain)) as f32, (64 >> (2 * grain)) - 1);
        let fade = thin.add(band_of(d) * 32);
        let s = d / REACH;
        let mut wx = eye.x + eye.fx * d - eye.rx * s * half + PAD as f32;
        let mut wy = eye.y + eye.fy * d - eye.ry * s * half + PAD as f32;
        let (ax, ay) = (eye.rx * s, eye.ry * s);
        let mut was = usize::MAX;
        let mut cells = core::ptr::null::<u8>();
        for i in from..from + WIDE {
            let (tx, ty) = (wx as i32, wy as i32);
            if wx < 0.0 || wy < 0.0 || tx >= world.cols || ty >= world.rows {
                *tone.add(i) = world.sky as u8;
            } else {
                let tile = (ty * world.cols + tx) as usize;
                if tile != was {
                    was = tile;
                    cells = at::<u8>(*plots.add(*floors.add(tile) as usize)).add(skip);
                }
                // Scaling by a power of two is exact. The mask drops the tile bits.
                let u = (wx * fine) as i32 & last;
                let v = (wy * fine) as i32 & last;
                let mut c = *cells.add(((v << shift) | u) as usize);
                if c == WATER {
                    let mut t = world.tide[0];
                    if d < 9.0 && world.tide[1] != 0.0 {
                        t += world.tide[1] * sin(clock + wx * 1.7 + wy * 8.3) * (0.7 + 0.3 * sin(wx * 5.1 - clock));
                    }
                    c = round(t.clamp(0.0, 16.0)) as u8;
                }
                *tone.add(i) = *fade.add(c as usize);
            }
            wx += ax;
            wy += ay;
        }
    }
}

/// The first trunk of a deep wood on this line of sight: how far, how dark, and which kind.
fn trunk(eye: &Eye, x: i32, y: i32, from: f32, to: f32, dx: f32, dy: f32) -> (f32, f32, u8) {
    const BOLES: f32 = 3.0;
    let mut cx = floor((eye.x + dx * (from + 1e-5)) * BOLES);
    let mut cy = floor((eye.y + dy * (from + 1e-5)) * BOLES);
    let a = dx * dx + dy * dy;
    let (x, y) = (x * 3, y * 3);
    while cx >= x && cy >= y && cx < x + 3 && cy < y + 3 {
        let own = hash(cx, cy);
        let round = 0.1 + 0.012 * (own & 3) as f32;
        let slack = 0.5 / BOLES - round;
        let ox = eye.x - (cx as f32 + 0.5) / BOLES - slack * ((own >> 2 & 7) as f32 / 3.5 - 1.0);
        let oy = eye.y - (cy as f32 + 0.5) / BOLES - slack * ((own >> 5 & 7) as f32 / 3.5 - 1.0);
        let b = ox * dx + oy * dy;
        let c = b * b - a * (ox * ox + oy * oy - round * round);
        if c > 0.0 {
            let d = (-b - sqrt(c)) / a;
            return (d, eye.shade((ox + dx * d) / round, (oy + dy * d) / round) - 2.0, 3);
        }
        let tx = if dx != 0.0 { ((cx + (dx > 0.0) as i32) as f32 / BOLES - eye.x) / dx } else { f32::INFINITY };
        let ty = if dy != 0.0 { ((cy + (dy > 0.0) as i32) as f32 / BOLES - eye.y) / dy } else { f32::INFINITY };
        if tx < ty { cx += if dx < 0.0 { -1 } else { 1 } } else { cy += if dy < 0.0 { -1 } else { 1 } }
    }
    (to, 16.0, 1)
}

#[no_mangle]
pub unsafe extern "C" fn draw_blocks() {
    let scene = &*SCENE;
    let world = &*at::<World>(scene.world);
    let eye = &scene.eye;
    let (tone, deep, kind) = (addr_of_mut!(TONE) as *mut u8, addr_of_mut!(DEEP) as *mut f32, addr_of_mut!(KIND) as *mut u8);
    let (thin, faces) = (addr_of_mut!(THIN) as *const u8, addr_of_mut!(FACES) as *const u8);
    let (block, skin, bed) = (at::<f32>(world.block), at::<u8>(world.skin), at::<u8>(world.bed));
    let barred = core::slice::from_raw_parts(at::<u32>(scene.barred), scene.barred_count as usize);
    let skins = at::<u32>(world.skins);
    for col in 0..WIDE {
        let mut clear = HIGH as i32;
        let k = (col as f32 + 0.5 - WIDE as f32 / 2.0) / REACH;
        let (dx, dy) = (eye.fx + eye.rx * k, eye.fy + eye.ry * k);
        let (mut x, mut y) = (floor(eye.x), floor(eye.y));
        let (sx, sy) = (if dx < 0.0 { -1 } else { 1 }, if dy < 0.0 { -1 } else { 1 });
        let ax = if dx != 0.0 { abs(1.0 / dx) } else { f32::INFINITY };
        let ay = if dy != 0.0 { abs(1.0 / dy) } else { f32::INFINITY };
        let mut tx = if dx != 0.0 { (if dx < 0.0 { eye.x - x as f32 } else { (x + 1) as f32 - eye.x }) * ax } else { f32::INFINITY };
        let mut ty = if dy != 0.0 { (if dy < 0.0 { eye.y - y as f32 } else { (y + 1) as f32 - eye.y }) * ay } else { f32::INFINITY };
        loop {
            let (mut from, face);
            if tx < ty {
                from = tx; tx += ax; x += sx; face = if dx < 0.0 { 1 } else { 3 };
            } else {
                from = ty; ty += ay; y += sy; face = if dy < 0.0 { 2 } else { 0 };
            }
            if from > FAR { break; }
            let to = tx.min(ty);
            if eye.level + REACH * (EYE - world.top) / from >= clear as f32 || clear <= 0 { break; }
            let (gx, gy) = (x + PAD, y + PAD);
            if gx < 0 || gy < 0 || gx >= world.cols || gy >= world.rows { break; }
            let tile = (gy * world.cols + gx) as usize;
            let tall = *block.add(tile);
            if tall == 0.0 || from < 0.02 { continue; }
            let mut own = *skin.add(tile) as u32;
            let trunks = from < 3.6 && own == world.wood;
            let (mut bark, mut is) = (0.0, 1);
            if trunks { (from, bark, is) = trunk(eye, x, y, from, to, dx, dy); }
            let near = REACH / from;
            let top = eye.level + (EYE - tall) * near;
            let foot = eye.level + EYE * near;
            let (y0, y1) = (ceil(top - 0.5).max(0), clear.min(ceil(foot - 0.5)));
            let band = band_of(from);
            let grain = if trunks || from < 3.6 { 0 } else if from < 9.0 { 1 } else { 2 };
            let (fine, wide) = (64 >> (2 * grain), 256 >> (2 * grain));
            let mut along = if face & 1 == 1 { eye.y + dy * from } else { eye.x + dx * from };
            if face == 0 || face == 1 { along = -along; }
            let u = floor(along * fine as f32) & (wide - 1);
            if barred.contains(&(tile as u32)) { own = scene.barred_skin; }
            let paint = at::<u8>(*skins.add(own as usize)).add([0, 32768, 32768 + 2048][grain] + u as usize);
            let shift = 8 - 2 * grain;
            let mut barks = [0u8; 32];
            let ink = if trunks {
                for n in 0..5 {
                    barks[12 + n] = *thin.add(band * 32 + (round(12.0 + n as f32 + bark).clamp(0, 16)) as usize);
                }
                barks.as_ptr()
            } else {
                faces.add((face * 4 + band) * 32)
            };
            let rise = from / REACH * fine as f32;
            let mut i = y0 as usize * WIDE + col;
            let mut v = (foot - y0 as f32 - 0.5) * rise;
            for _ in y0..y1 {
                *tone.add(i) = *ink.add(*paint.add((v as usize) << shift) as usize);
                *deep.add(i) = from;
                *kind.add(i) = is;
                i += WIDE;
                v -= rise;
            }
            clear = clear.min(y0);
            if tall < EYE {
                let back = ceil(eye.level + REACH * (EYE - tall) / to - 0.5).max(0);
                let mut i = back as usize * WIDE + col;
                for row in back..clear {
                    let d = REACH * (EYE - tall) / (row as f32 + 0.5 - eye.level);
                    let (px, py) = (eye.x + dx * d - x as f32, eye.y + dy * d - y as f32);
                    let c = if *bed.add(tile) == 0 { 3 }
                        else if py < 0.3 { PAPER }
                        else if px < 0.08 || px > 0.92 || py > 0.92 { INK }
                        else if (floor(px * 6.0) + floor(py * 6.0)) & 1 != 0 { WARM }
                        else { 4 };
                    *tone.add(i) = *thin.add(band * 32 + c as usize);
                    *deep.add(i) = d;
                    *kind.add(i) = 1;
                    i += WIDE;
                }
                clear = clear.min(back);
            }
        }
    }
}

unsafe fn lay(cut: &Cut, depth: f32, x: f32, foot: f32, size: f32, scale: f32, lean: f32, rows: f32) {
    let grain = if size > 36.0 { 0 } else if size > 15.0 { 1 } else { 2 };
    let from = &cut.grain[grain];
    let (tones, nears) = (at::<u8>(from.tone), at::<i8>(from.near));
    let (tone, deep, kind) = (addr_of_mut!(TONE) as *mut u8, addr_of_mut!(DEEP) as *mut f32, addr_of_mut!(KIND) as *mut u8);
    let fade = (addr_of_mut!(THIN) as *const u8).add(band_of(depth) * 32);
    let k = (64 >> grain) as f32 / size;
    let solid = if cut.thin != 0 { 2 } else { 1 };
    let half = from.wide as f32 / 2.0 / k;
    let tall = (from.high as f32 / k).min(rows);
    let (y1, y0) = ((HIGH as i32).min(ceil(foot - 0.5)), ceil(foot - tall - 0.5).max(0));
    let step = scale * NEAR_STEP;
    for y in y0..y1 {
        let v = ((foot - y as f32 - 0.5) * k) as u32;
        if v >= from.high { continue; }
        let left = x - half + if lean != 0.0 { lean * (v as f32 / from.high as f32) } else { 0.0 };
        let x0 = ceil(left - 0.5).max(0);
        let x1 = (WIDE as i32).min(ceil(left + 2.0 * half - 0.5));
        let src = (v * from.wide) as usize;
        let mut u = (x0 as f32 + 0.5 - left) * k;
        let row = y as usize * WIDE;
        for c in x0..x1 {
            let s = src + u as usize;
            u += k;
            let t = *tones.add(s);
            if t == NONE { continue; }
            let i = row + c as usize;
            let d = depth + step * *nears.add(s) as f32;
            if d < NEAR || d >= *deep.add(i) { continue; }
            *tone.add(i) = *fade.add(t as usize);
            *deep.add(i) = d;
            *kind.add(i) = solid;
        }
    }
}

unsafe fn shade(eye: &Eye, x: f32, y: f32, round: f32) {
    let depth = eye.ahead(x, y);
    if depth < 0.6 || depth > BANDS[1] { return; }
    let (tone, deep, kind) = (addr_of_mut!(TONE) as *mut u8, addr_of_mut!(DEEP) as *const f32, addr_of_mut!(KIND) as *const u8);
    let size = REACH / depth;
    let cx = column(eye.aside(x, y), depth) + round * size * 0.3;
    let cy = eye.row(0.0, depth);
    let wide = round * size;
    let high = (wide * EYE / depth).max(1.0);
    let fade = (*addr_of_mut!(THIN))[band_of(depth) * 32 + 9];
    for v in ceil(cy - high).max(0)..(HIGH as i32).min(ceil(cy + high)) {
        let off = (v as f32 + 0.5 - cy) / high;
        let reach = wide * sqrt((1.0 - off * off).max(0.0));
        for u in ceil(cx - reach).max(0)..(WIDE as i32).min(ceil(cx + reach)) {
            let i = v as usize * WIDE + u as usize;
            if *kind.add(i) == 0 && *deep.add(i) < 1e6 && *tone.add(i) < fade { *tone.add(i) = fade; }
        }
    }
}

unsafe fn upright(world: &World, eye: &Eye, s: &Stand) {
    let (mut za, mut zb) = (eye.ahead(s.ends[0], s.ends[1]), eye.ahead(s.ends[2], s.ends[3]));
    let (mut sa, mut sb) = (eye.aside(s.ends[0], s.ends[1]), eye.aside(s.ends[2], s.ends[3]));
    if za.max(zb) < 0.2 || za.min(zb) > FAR { return; }
    let (mut ua, mut ub) = (0.0, 1.0);
    if za < 0.2 { let cut = (0.2 - za) / (zb - za); sa += (sb - sa) * cut; za = 0.2; ua = cut; }
    if zb < 0.2 { let cut = (0.2 - zb) / (za - zb); sb += (sa - sb) * cut; zb = 0.2; ub = 1.0 - cut * (1.0 - ua); }
    let (xa, xb) = (column(sa, za), column(sb, zb));
    if abs(xb - xa) < 0.5 { return; }
    let (nx, ny) = (s.ends[3] - s.ends[1], s.ends[0] - s.ends[2]);
    let mut long = sqrt(nx * nx + ny * ny);
    if nx * (eye.x - s.ends[0]) + ny * (eye.y - s.ends[1]) <= 0.0 { long = -long; }
    let dark = if s.reads != 0 { 0.0 } else { eye.shade(nx / long, ny / long) + 4.0 };
    let paint = at::<u8>(*at::<u32>(world.paints).add(s.model as usize)); // 64 along and 32 up
    let (tone, deep, kind) = (addr_of_mut!(TONE) as *mut u8, addr_of_mut!(DEEP) as *mut f32, addr_of_mut!(KIND) as *mut u8);
    for c in ceil(xa.min(xb) - 0.5).max(0)..(WIDE as i32).min(ceil(xa.max(xb) - 0.5)) {
        let f = (c as f32 + 0.5 - xa) / (xb - xa);
        let depth = 1.0 / (1.0 / za + (1.0 / zb - 1.0 / za) * f);
        let mut u = (ua / za + (ub / zb - ua / za) * f) * depth;
        if s.reads != 0 && xa > xb { u = 1.0 - u; }
        let col = (u * 64.0).clamp(0.0, 63.0) as usize;
        let fade = (addr_of_mut!(THIN) as *const u8).add(band_of(depth) * 32);
        let (top, foot) = (eye.row(s.high, depth), eye.row(s.low, depth));
        for y in ceil(top - 0.5).max(0)..(HIGH as i32).min(ceil(foot - 0.5)) {
            let i = y as usize * WIDE + c as usize;
            if depth >= *deep.add(i) { continue; }
            let v = ((foot - y as f32 - 0.5) / (foot - top) * 32.0) as usize;
            let mut t = *paint.add(v.min(31) * 64 + col);
            if t <= 16 { t = round(t as f32 + dark).clamp(0, 16) as u8; }
            *tone.add(i) = *fade.add(t as usize);
            *deep.add(i) = depth;
            *kind.add(i) = 1;
        }
    }
}

unsafe fn place(world: &World, eye: &Eye, s: &Stand, time: f32, trodden: bool) {
    if s.shade != 0.0 { shade(eye, s.x, s.y, s.shade); }
    if s.bare != 0 { return; }
    if s.span != 0 { return upright(world, eye, s); }
    let depth = eye.ahead(s.x, s.y);
    if depth < 0.3 || depth > FAR { return; }
    let side = eye.aside(s.x, s.y);
    if abs(side) > depth + 1.0 { return; }
    let size = REACH / depth * s.size;
    let turn = (atan2(eye.x - s.x, s.y - eye.y) - core::f32::consts::PI) * (16.0 / core::f32::consts::TAU);
    let cut = (round(turn + s.side as f32) & 15) as usize;
    let lean = if s.sway != 0.0 && time != 0.0 { s.sway * size * 0.05 * sin(time * 1.3 + s.x * 0.7 + s.y * 0.4) } else { 0.0 };
    let cut = &*at::<Cut>(*at::<u32>(world.cuts).add(s.model as usize * 16 + cut));
    lay(cut, depth, column(side, depth), eye.row(s.lift, depth), size, s.size, lean, if trodden { size * 0.16 } else { f32::INFINITY });
}

#[no_mangle]
pub unsafe extern "C" fn draw_stands() {
    let scene = &*SCENE;
    let world = &*at::<World>(scene.world);
    let eye = &scene.eye;
    let (first, stands, busy) = (at::<u16>(world.first), at::<Stand>(world.stands), at::<u8>(scene.busy));
    let (x0, y0, far) = (floor(eye.x), floor(eye.y), FAR as i32);
    for y in (y0 - far).max(-PAD)..=(world.rows - PAD - 1).min(y0 + far) {
        for x in (x0 - far).max(-PAD)..=(world.cols - PAD - 1).min(x0 + far) {
            let tile = ((y + PAD) * world.cols + x + PAD) as usize;
            let (from, to) = (*first.add(tile), *first.add(tile + 1));
            if from == to { continue; }
            let ahead = eye.ahead(x as f32 + 0.5, y as f32 + 0.5);
            if ahead < -0.8 || abs(eye.aside(x as f32 + 0.5, y as f32 + 0.5)) > ahead + 2.2 { continue; }
            let trodden = *busy.add(tile >> 3) >> (tile & 7) & 1 != 0;
            for n in from..to {
                let s = &*stands.add(n as usize);
                place(world, eye, s, scene.time, trodden && s.crop != 0);
            }
        }
    }
    for n in 0..scene.extra_count {
        place(world, eye, &*at::<Stand>(scene.extras).add(n as usize), scene.time, false);
    }
}

#[no_mangle]
pub unsafe extern "C" fn draw_outline() {
    let (tone, deep, kind) = (addr_of_mut!(TONE) as *mut u8, addr_of_mut!(DEEP) as *const f32, addr_of_mut!(KIND) as *const u8);
    for y in 0..HIGH - 1 {
        // Four adjacent pairs at once. Skip a group only if neither direction
        // can have an outline. Keep the last three cells and painting order.
        let end = (y + 1) * WIDE - 1;
        let mut start = y * WIDE;
        while start < end {
            let next = (start + 4).min(end);
            if next < end {
                let kinds = |i| kind.add(i).cast::<u32>().read_unaligned();
                if (kinds(start) | kinds(start + 1) | kinds(start + WIDE)) & 0x01010101 == 0 {
                    start = next;
                    continue;
                }
            }
            for i in start..next {
                let k = *kind.add(i);
                for n in [i + 1, i + WIDE] {
                    if (k | *kind.add(n)) & 1 == 0 { continue; }
                    let (a, b) = (*deep.add(i), *deep.add(n));
                    if abs(a - b) < 0.08 { continue; }
                    let (near, far, close, gap) = if a < b { (i, n, a, b - a) } else { (n, i, b, a - b) };
                    let own = *kind.add(near);
                    if own & 1 == 0 || *kind.add(far) == 2 || close > BANDS[1] { continue; }
                    if gap < if own == 3 { 0.08 } else { 0.28 + 0.05 * close } { continue; }
                    let (t, past) = (*tone.add(near), *tone.add(far));
                    if t == 16 && past >= 12 && past != PAPER { *tone.add(near) = PAPER; }
                    else if t != WARM && t != PAPER { *tone.add(near) = INK; }
                }
            }
            start = next;
        }
    }
}

// Four Bayer rows, with three repeated columns to allow for yaw.
static PAPER_BITS: [[[u8; 32]; 7]; 4] = {
    let mut table = [[[0; 32]; 7]; 4];
    let mut i = 0;
    while i < 4 * 7 * 32 {
        let (y, x, t) = (i / 224, i / 32 % 7, (i % 32) as u8);
        let least = BAYER[y * 4 + (x & 3)];
        let dark = if t <= 16 { least < t } else { t == INK || t == WARM };
        table[y][x][t as usize] = if dark { 0 } else { 3 };
        i += 1;
    }
    table
};

/// The tones through the screen. The web's third colour is ink here.
#[no_mangle]
pub unsafe extern "C" fn draw_develop() {
    let eye = &(*SCENE).eye;
    let tone = addr_of_mut!(TONE) as *const u8;
    let frame = addr_of_mut!(FRAME) as *mut u8;
    let slip = round(eye.yaw * core::f32::consts::FRAC_2_PI * WIDE as f32) & 3;
    for y in 0..HIGH {
        let paper = &PAPER_BITS[y & 3][slip as usize..];
        let row = tone.add(y * WIDE);
        let out = frame.add(y * 2 * STRIDE);
        for b in 0..WIDE / 4 {
            let c = row.add(b * 4);
            *out.add(b) = paper[0][(*c & 31) as usize] << 6 | paper[1][(*c.add(1) & 31) as usize] << 4
                | paper[2][(*c.add(2) & 31) as usize] << 2 | paper[3][(*c.add(3) & 31) as usize];
        }
        core::ptr::copy_nonoverlapping(out, out.add(STRIDE), WIDE / 4);
    }
}

/// How many bits are set in a box of a drawing
unsafe fn weight(bits: *const u32, n: usize, x0: usize, x1: usize, y0: usize, y1: usize) -> u32 {
    // The common small box fits in one word per row. In particular a
    // single sample needs neither a population count nor a loop.
    if x1 == x0 + 1 && y1 == y0 + 1 {
        return (*bits.add(y0 * (n / 32) + (x0 >> 5)) >> (31 - (x0 & 31))) & 1;
    }
    let mut sum = 0;
    for y in y0..y1 {
        let row = bits.add(y * n / 32);
        let mut x = x0;
        while x < x1 {
            let to = x1.min((x | 31) + 1);
            let word = *row.add(x >> 5) << (x & 31) >> (32 - (to - x));
            sum += if to - x == 1 { word & 1 } else { word.count_ones() };
            x = to;
        }
    }
    sum
}

#[no_mangle]
pub unsafe extern "C" fn draw_figures() {
    let scene = &*SCENE;
    let eye = &scene.eye;
    let deep = addr_of_mut!(DEEP) as *const f32;
    let frame = addr_of_mut!(FRAME) as *mut u8;
    for f in 0..scene.figure_count {
        let of = &*at::<Figure>(scene.figures).add(f as usize);
        let depth = eye.ahead(of.x, of.y);
        if depth < 0.3 || depth > FAR { continue; }
        let size = round(128.0 * 1.4 / depth).max(3);
        let n = of.n as usize;
        let left = round(2.0 * column(eye.aside(of.x, of.y), depth) - size as f32 / 2.0);
        let top = round(2.0 * eye.row(of.up, depth) + of.foot * size as f32) - size;
        let faint = band_of(depth) > 1;
        let (ink, all) = (at::<u32>(of.ink), at::<u32>(of.all));
        let columns = (-left).max(0)..size.min(400 - left);
        if columns.is_empty() { continue; }
        // In an enlargement the sampling box is exactly one source bit.
        // Map each visible column once, then test the silhouette before depth.
        if size as usize >= n {
            let mut source = [0u16; 400];
            for u in columns.clone() {
                source[(left + u) as usize] = (u as usize * n / size as usize) as u16;
            }
            for v in (-top).max(0)..size.min(240 - top) {
                let row = v as usize * n / size as usize * (n / 32);
                let line = (top + v) as usize;
                for px in (left + columns.start) as usize..(left + columns.end) as usize {
                    let x = source[px] as usize;
                    let word = row + (x >> 5);
                    let mask = 0x80000000 >> (x & 31);
                    if *all.add(word) & mask == 0 { continue; }
                    if *deep.add((line >> 1) * WIDE + (px >> 1)) < depth - 0.05 { continue; }
                    let byte = frame.add(line * STRIDE + (px >> 3));
                    let bit = 0x80u8 >> (px & 7);
                    let dark = *ink.add(word) & mask != 0
                        && (!faint || BAYER[(line >> 1 & 3) * 4 + (px >> 1 & 3)] < 10);
                    if dark { *byte &= !bit } else { *byte |= bit }
                }
            }
            continue;
        }
        // Boundaries are shared by all rows of a reduced strip (128 square).
        let mut edges = [0u8; 129];
        for u in 0..=size as usize {
            edges[u] = (u * n / size as usize) as u8;
        }
        for v in (-top).max(0)..size.min(240 - top) {
            let y0 = v as usize * n / size as usize;
            let y1 = (y0 + 1).max((v + 1) as usize * n / size as usize);
            let line = (top + v) as usize;
            for u in columns.clone() {
                let px = (left + u) as usize;
                if *deep.add((line >> 1) * WIDE + (px >> 1)) < depth - 0.05 { continue; }
                let x0 = edges[u as usize] as usize;
                let x1 = edges[u as usize + 1] as usize;
                let area = ((y1 - y0) * (x1 - x0)) as u32;
                if weight(all, n, x0, x1, y0, y1) * 2 < area { continue; }
                let mut dark = weight(ink, n, x0, x1, y0, y1) * 2 >= area;
                if dark && faint { dark = BAYER[(line >> 1 & 3) * 4 + (px >> 1 & 3)] < 10; }
                let (byte, bit) = (frame.add(line * STRIDE + (px >> 3)), 0x80u8 >> (px & 7));
                if dark { *byte &= !bit } else { *byte |= bit }
            }
        }
    }
}
