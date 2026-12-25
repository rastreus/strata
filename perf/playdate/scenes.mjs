// node perf/playdate/scenes.mjs web/strata.wasm trace.json OUT
// What the probe reads, from the web shell's own files: OUT/turns.json has every command of
// the journey with what kind of turn it was, OUT/save.json how the journey ends in Wasm, and
// OUT/scenes.bin the country as tables with OUT/scenes.json to find its way about in them.
// The web's renderer runs here at the console's size and takes the same pictures.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inflateSync } from "node:zlib";

const [wasmFile, traceFile, out] = process.argv.slice(2);
const root = new URL("../../", import.meta.url).pathname;
const text = file => readFileSync(join(root, file), "utf8");

/* ---------- The web's own two files, with only the size of the window changed ---------- */
function run(file, changes, need) {
  let source = text(file);
  for (const [from, to] of changes) {
    assert.equal(source.split(from).length, 2, file + " no longer has one: " + from);
    source = source.replace(from, to);
  }
  const module = { exports: {} };
  new Function("module", "require", source)(module, () => need);
  return module.exports;
}
const Lens = run("web/strata-lens.js", [
  ["var WIDE = 240, HIGH = 160;", "var WIDE = 200, HIGH = 120;"],
  ["var REACH = 120;", "var REACH = 100;"],
  ["var LEVEL = 78;", "var LEVEL = 58;"]
]);
const Country = run("web/strata-country.js", [
  ["around: around,", "around: around, groundOf: groundOf, skinOf: skinOf, ROOMS: ROOMS,"]
], Lens);
const page = {};
new Function("window", "document", text("pieces.js") + text("dex.js"))(page, {});
const { WIDE, HIGH, FAR } = Lens;
const MODELS = Object.keys(Country.MODELS), PAD = 16;

/* ---------- The journey, in Wasm ---------- */
const { exports: wasm } = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(wasmFile)));
const told = key => Buffer.from(wasm.memory.buffer, wasm[`game_${key}_ptr`](), wasm[`game_${key}_len`]()).toString();
function tell(command) {
  const bytes = Buffer.from(JSON.stringify(command)), at = wasm.wasm_alloc(bytes.length);
  new Uint8Array(wasm.memory.buffer, at, bytes.length).set(bytes);
  assert.equal(wasm.game_step(at, bytes.length), 0);
  wasm.wasm_dealloc(at, bytes.length);
  return JSON.parse(told("view"));
}
wasm.game_init(42, 0);
const opening = process.argv[5] === "opening";
const trace = JSON.parse(readFileSync(traceFile, "utf8"));
let was = JSON.parse(told("view"));
const walked = [], maps = new Map(), kinds = [];
for (const command of trace) {
  const now = tell(command);
  const kind = command.NewRun ? "a new journey" : was.map.id !== now.map.id ? "a crossing" :
    was.mode === "overworld" && now.mode === "overworld" && command.Move ? "a step" :
    was.battle || now.battle ? "a battle" : was.dialogue || now.dialogue ? "a conversation" : "the rest";
  kinds.push(kind);
  if (now.mode === "overworld") {
    if (!maps.has(now.map.id)) walked.push({ now, way: now.facing.replace(/^./, c => c.toUpperCase()), first: true });
    maps.set(now.map.id, now.map);
    if (kind === "a step" && (was.player_x !== now.player_x || was.player_y !== now.player_y)) walked.push({ now, way: command.Move });
  }
  if (opening && walked.length) break;
  was = now;
}
wasm.game_save_prepare();
const length = wasm.game_save_prepare();
writeFileSync(join(out, "save.json"), Buffer.from(wasm.memory.buffer, wasm.game_save_ptr(), length));
writeFileSync(join(out, "turns.json"), JSON.stringify(trace.map((command, i) => [kinds[i], JSON.stringify(command)])));

/* ---------- Tables, every one counted from the start ---------- */
const parts = [];
let size = 0;
function put(array) { // a typed array or a Buffer, on a four-byte line
  const bytes = Buffer.from(array.buffer, array.byteOffset, array.byteLength);
  const at = size, pad = -bytes.length & 3;
  parts.push(bytes, Buffer.alloc(pad));
  size += bytes.length + pad;
  return at;
}
function once(make) { // the same thing is put down once
  const kept = new Map();
  return key => {
    if (!kept.has(key)) kept.set(key, make(key));
    return kept.get(key);
  };
}
function record(fields) { // [kind, value] pairs, as Rust's repr(C) lays them out
  const view = Buffer.alloc(fields.reduce((n, [k]) => n + (k === "b" ? 1 : k === "h" ? 2 : 4), 0));
  let at = 0;
  for (const [k, v] of fields) {
    if (k === "f") at = view.writeFloatLE(v, at);
    else if (k === "i") at = view.writeInt32LE(v, at);
    else if (k === "u") at = view.writeUInt32LE(v, at);
    else if (k === "h") at = view.writeUInt16LE(v, at);
    else at = view.writeUInt8(v, at);
  }
  return view;
}
const grains = once(list => put(Buffer.concat(list.map(Buffer.from))));

// A cut, with its depth in ninetieths of a tile: a byte, where the web has a float
let cutBytes = {};
const cutAt = once(key => {
  const [name, side] = key.split(":"), cut = Country.cutOf(name, Number(side));
  const from = size;
  const fields = [["u", cut.thin ? 1 : 0]];
  for (const { wide, high, tone, near } of cut) {
    const depth = Int8Array.from(near, d => Math.round(d * 90));
    assert.ok(near.every(d => Math.abs(d * 90) < 127.5));
    fields.push(["u", wide], ["u", high], ["u", put(tone)], ["u", put(depth)]);
  }
  const at = put(record(fields));
  cutBytes[name] = (cutBytes[name] || 0) + size - from;
  return at;
});
const paintings = new Map(), painted = []; // spans' own paint, drawn once: 64 along, 32 up
function painting(paint) {
  const cells = new Uint8Array(64 * 32);
  for (let v = 0; v < 32; v++) for (let u = 0; u < 64; u++) {
    const t = paint((u + 0.5) / 64, (v + 0.5) / 32);
    cells[v * 64 + u] = t <= 16 ? Math.max(0, Math.round(t)) : t;
  }
  const key = Buffer.from(cells).toString("latin1");
  if (!paintings.has(key)) {
    paintings.set(key, painted.length);
    painted.push(put(cells));
  }
  return paintings.get(key);
}
function stand(s, used) {
  const model = s.span ? painting(s.paint) : s.name ? MODELS.indexOf(s.name) : 0;
  assert.ok(model >= 0, s.name);
  if (!s.span && s.name) used.add(s.name);
  return record([["f", s.x], ["f", s.y], ["f", s.lift || 0], ["f", s.size || 0], ["f", s.shade || 0], ["f", s.sway || 0],
    ["f", s.x0 || 0], ["f", s.y0 || 0], ["f", s.x1 || 0], ["f", s.y1 || 0], ["f", s.low || 0], ["f", s.high || 0],
    ["h", model], ["b", (s.side || 0) & 15], ["b", s.crop ? 1 : 0],
    ["b", s.span ? 1 : 0], ["b", s.reads ? 1 : 0], ["b", s.span || s.name ? 0 : 1], ["b", 0]]);
}

/* ---------- Creatures, from their own strips: ink and outline, a bit to a pixel ---------- */
const strip = once(slug => { // eight bits of grey or one, no colours
  const png = readFileSync(join(root, "web/views", slug + ".png")), data = [];
  let wide, high;
  for (let at = 8; at < png.length;) {
    const long = png.readUInt32BE(at), kind = png.toString("latin1", at + 4, at + 8), body = png.subarray(at + 8, at + 8 + long);
    if (kind === "IHDR") {
      wide = body.readUInt32BE(0); high = body.readUInt32BE(4);
      assert.deepEqual([...body.subarray(8, 13)], [1, 0, 0, 0, 0], slug);
    }
    if (kind === "IDAT") data.push(body);
    at += 12 + long;
  }
  const raw = inflateSync(Buffer.concat(data)), row = wide / 8, bits = Buffer.alloc(row * high);
  for (let y = 0; y < high; y++) {
    const filter = raw[y * (row + 1)];
    for (let x = 0; x < row; x++) {
      const a = x ? bits[y * row + x - 1] : 0, b = y ? bits[(y - 1) * row + x] : 0, c = x && y ? bits[(y - 1) * row + x - 1] : 0;
      const p = a + b - c, near = [a, b, c].reduce((m, v) => Math.abs(p - v) < Math.abs(p - m) ? v : m, a);
      bits[y * row + x] = raw[y * (row + 1) + 1 + x] + [0, a, b, a + b >> 1, near][filter];
    }
  }
  return { wide, bits };
});
const drawnOf = once(key => {
  const [slug, side] = key.split(":"), { wide: n, bits } = strip(slug), rgba = new Uint8Array(n * n * 4);
  for (let i = 0; i < n * n; i++) {
    const at = Number(side) * n * n + i;
    rgba[i * 4] = bits[at >> 3] >> (7 - (at & 7)) & 1 ? 255 : 0;
  }
  return Country.cutOut(rgba, n);
});
const figureAt = once(key => {
  const { n, cells } = drawnOf(key), ink = new Uint32Array(n * n / 32), all = new Uint32Array(n * n / 32);
  cells.forEach((c, i) => {
    if (c) all[i >> 5] |= 1 << (31 - (i & 31));
    if (c === 2) ink[i >> 5] |= 1 << (31 - (i & 31));
  });
  return [n, put(ink), put(all)];
});

/* ---------- A map, as the picture wants it ---------- */
const worlds = new Map();
function worldAt(map, abilities) {
  const key = map.id + map.tiles.join("") + abilities.join();
  if (worlds.has(key)) return worlds.get(key);
  const world = Country.survey(map, abilities), n = world.cols * world.rows;
  const land = Country.LANDS[world.land], used = new Set(), skins = [], plots = [];
  const wood = Country.skinOf("wood", world.land), barred = Country.skinOf("barred", world.land);
  const index = (list, thing) => list.indexOf(thing) < 0 ? list.push(thing) - 1 : list.indexOf(thing);
  const skin = Uint8Array.from({ length: n }, (_, i) => world.skin[i] ? index(skins, world.skin[i]) : 255);
  const floor = Uint16Array.from({ length: n }, (_, i) => index(plots, Country.groundOf(world, i % world.cols - PAD, (i / world.cols | 0) - PAD)));
  const bed = Uint8Array.from({ length: n }, (_, i) => world.at(i % world.cols - PAD, (i / world.cols | 0) - PAD) === "Z" ? 1 : 0);
  const first = new Uint16Array(n + 1), stands = [];
  for (let i = 0; i < n; i++) {
    first[i] = stands.length;
    for (const s of world.stands[i] || []) stands.push(stand(s, used));
  }
  first[n] = stands.length;
  assert.ok(stands.length < 65536);
  const woodSkin = index(skins, wood), barredSkin = index(skins, barred);
  const bytes = { tables: Math.ceil(n * 7 + n / 8) + first.byteLength, stands: stands.length * 56, skins: skins.length * 34944, ground: plots.length * 4369 };
  const made = { map, world, used, bytes, plots: plots.length, stands: stands.length, barredSkin,
    fields: () => {
      const cuts = new Uint32Array(MODELS.length * 16);
      MODELS.forEach((name, m) => { if (used.has(name)) for (let side = 0; side < 16; side++) cuts[m * 16 + side] = cutAt(name + ":" + side); });
      return record([["i", world.cols], ["i", world.rows], ["u", world.inside ? 1 : 0],
        ["u", world.room === Country.ROOMS.conservatory ? 1 : world.room === Country.ROOMS.loom_vault ? 2 : 0],
        ["f", world.ceiling], ["f", world.top], ["f", world.inside ? 0 : land.air],
        ["u", world.inside ? 0 : 4 * Math.round(Math.min(16, land.air) / 4)],
        ["f", land.tide[0]], ["f", land.tide[1]], ["f", land.tide[2]], ["u", woodSkin],
        ["u", put(world.block)], ["u", put(skin)], ["u", put(floor)], ["u", put(bed)], ["u", put(first)],
        ["u", put(Buffer.concat(stands.length ? stands : [Buffer.alloc(4)]))],
        ["u", put(Uint32Array.from(skins, grains))], ["u", put(Uint32Array.from(plots, grains))],
        ["u", put(cuts)], ["u", put(Uint32Array.from(painted.length ? painted : [0]))]]);
    } };
  worlds.set(key, made);
  return made;
}

/* ---------- What the shell adds, as strata-app.js has it in stage() and extrasOf() ---------- */
function stage(now) {
  const map = now.map, barred = [], met = [], extras = [], busy = new Set([now.player_x + "," + now.player_y]);
  const tileAt = (x, y) => (map.tiles[y] || "")[x];
  for (const e of map.entities) {
    if (e.active && e.kind !== "portal" && e.kind !== "trace") {
      busy.add(e.x + "," + e.y);
      if (e.kind === "prop") for (let n = 0; n < 25; n++) busy.add(e.x - 2 + n % 5 + "," + (e.y - 2 + Math.floor(n / 5)));
      if (e.kind === "npc" && e.svg_file) met.push(e);
    }
    const reach = e.kind === "trace" ? 6 : FAR;
    if (Math.abs(e.x - now.player_x) > reach || Math.abs(e.y - now.player_y) > reach) continue;
    if (e.kind === "portal") {
      if (!map.interior && tileAt(e.x, e.y) !== "d") extras.push(...Country.landing(e.x, e.y));
      if (e.active) continue;
      if (tileAt(e.x, e.y) === "d") barred.push([e.x, e.y]);
      extras.push(...Country.shut(map, e.x, e.y, e.asks && page.RastreusDex.SIGILS[e.asks]));
    } else if (e.active) {
      const on = Country.perch(map, e.x, e.y);
      extras.push({ name: { chest: "chest", mark: "cairn", prop: e.id, trace: e.id }[e.kind], x: on.x, y: on.y,
        side: 0, size: 1, shade: e.kind === "trace" ? 0 : e.kind === "npc" ? 0.17 : 0.24 });
    }
  }
  return { met, busy, barred, extras };
}

// Share the survey, cuts and packed figures without making the cartridge
// depend on any reference pixels or on the rest of the journey.
if (opening) {
  const { pack } = await import("../../playdate/art.mjs");
  const { now } = walked[0];
  pack({ out, now, own: worldAt(now.map, now.abilities), stage, stand, figureAt,
    drawnOf, Country, put, parts, record });
  process.exit(0);
}

/* ---------- The pictures ---------- */
const COUNT = 60;
const picked = walked.filter((w, i) => w.first || i % Math.ceil(walked.length / COUNT) === 0);
const scenes = [];
for (const { now, way } of picked) {
  const own = worldAt(now.map, now.abilities), staged = stage(now);
  const [sx, sy] = Lens.STEPS[way];
  // As it is come to, half-way there, and half-way through turning the head
  for (const [pose, back, turn] of [["at rest", 0, 0], ["in a step", 0.5, 0], ["in a turn", 0, -Math.PI / 4]]) {
    const eye = Lens.eyeAt(now.player_x - sx * back, now.player_y - sy * back, Lens.yawOf(way) + turn), time = 1.7;
    const things = staged.extras.map(s => {
      const shelf = s.name === "chest" && own.world.inside && own.world.block[own.world.index(Math.floor(s.x), Math.floor(s.y))];
      return stand(shelf ? { ...s, lift: shelf } : s, own.used);
    });
    const met = staged.met.map(e => {
      const on = Country.perch(now.map, e.x, e.y), slug = page.RastreusPieces.find(p => p.art === e.svg_file).id;
      const near = Math.abs(e.x - now.player_x) + Math.abs(e.y - now.player_y) <= 2;
      const gaze = near ? Math.atan2(eye.x - on.x, -(eye.y - on.y)) : Lens.yawOf("Down");
      return { on, key: slug + ":" + Lens.viewOf(eye, on.x, on.y, gaze, 48), depth: Lens.ahead(eye, on.x, on.y) };
    }).filter(m => m.depth >= 0.3 && m.depth <= FAR).sort((a, b) => b.depth - a.depth);

    Country.look({ map: now.map, abilities: now.abilities, eye, time, extras: staged.extras, busy: staged.busy, barred: staged.barred });
    const px = new Uint8Array(4 * WIDE * HIGH), inks = { paper: 0, ink: 1, warm: 1 };
    Country.develop(eye, px, 2 * WIDE, inks);
    for (const m of met) Country.figure(eye, drawnOf(m.key), m.on.x, m.on.y, m.on.up, [0, 0], px, 2 * WIDE, inks);
    const want = Buffer.alloc(52 * 2 * HIGH);
    px.forEach((p, i) => { if (!p) want[(i / 400 | 0) * 52 + (i % 400 >> 3)] |= 0x80 >> (i % 400 & 7); });

    const busy = Buffer.alloc((own.world.cols * own.world.rows >> 3) + 1);
    for (const tile of staged.busy) {
      const [x, y] = tile.split(",").map(Number), i = own.world.index(x, y);
      if (x >= -PAD && y >= -PAD && x < own.world.cols - PAD && y < own.world.rows - PAD) busy[i >> 3] |= 1 << (i & 7);
    }
    scenes.push({ own, pose, eye, time, things, met, want, busy, barred: staged.barred, map: now.map.id });
  }
}
const placed = new Map();
const index = scenes.map(s => {
  if (!placed.has(s.own)) placed.set(s.own, put(s.own.fields()));
  const { eye } = s;
  const figures = s.met.map(m => {
    const [n, ink, all] = figureAt(m.key);
    return record([["f", m.on.x], ["f", m.on.y], ["f", m.on.up], ["f", drawnOf(m.key).bare], ["u", n], ["u", ink], ["u", all]]);
  });
  const list = l => put(l.length ? Buffer.concat(l) : Buffer.alloc(4));
  return { map: s.map, pose: s.pose, figures: figures.length, want: put(s.want), scene: put(record([
    ["u", placed.get(s.own)],
    ["f", eye.x], ["f", eye.y], ["f", eye.yaw], ["f", eye.fx], ["f", eye.fy], ["f", eye.rx], ["f", eye.ry], ["f", eye.level],
    ["f", s.time], ["u", list(s.things)], ["u", s.things.length], ["u", list(figures)], ["u", figures.length], ["u", put(s.busy)],
    ["u", put(Uint32Array.from(s.barred.length ? s.barred.map(([x, y]) => s.own.world.index(x, y)) : [0]))], ["u", s.barred.length], ["u", s.own.barredSkin]])) };
});

/* ---------- And what each map would have to keep to hand ---------- */
const sizes = [...placed.keys()].map(({ map, used, bytes, plots, stands }) => {
  const people = new Set(map.entities.filter(e => e.kind === "npc" && e.svg_file).map(e => e.svg_file)).size;
  const cuts = [...used].reduce((sum, name) => sum + cutBytes[name], 0);
  const views = people * 48 * 4096; // ink and outline, 128 square
  return { map: map.id, ...bytes, cuts, views, plots, stands, people, all: Object.values(bytes).reduce((a, b) => a + b, cuts + views) };
});
writeFileSync(join(out, "scenes.bin"), Buffer.concat(parts));
writeFileSync(join(out, "scenes.json"), JSON.stringify({ scenes: index, sizes, maps: maps.size }));
