// Generates standalone per-map STM1 binary art tables for all 12 maps (<= 8 MB resident each),
// manifest.json, poses.bin (all 213 journey poses for exact differential and hardware timing),
// sweep.bin (phase 15's 98 Doorstep poses and the save they are taken from) and live.bin (the
// saves behind both, for verify.py to come to the same pictures by way of the seam).
//
// Usage:
//   node blood/playdate/art.mjs OUT_DIR [RUST_HASHES_JSON]
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inflateSync } from "node:zlib";

const [outDir, hashesFile] = process.argv.slice(2);
assert.ok(outDir, "usage: node blood/playdate/art.mjs OUT_DIR [RUST_HASHES_JSON]");
const root = new URL("../../", import.meta.url).pathname;
const text = file => readFileSync(join(root, file), "utf8");

// Load web lens and country renderer at Playdate 200x120 geometry (REACH=100, LEVEL=58).
function run(file, changes, need) {
  let source = text(file);
  for (const [from, to] of changes) {
    assert.equal(source.split(from).length, 2, `${file} no longer has one: ${from}`);
    source = source.replace(from, to);
  }
  const module = { exports: {} };
  new Function("module", "require", source)(module, () => need);
  return module.exports;
}
const Lens = run("web/strata-lens.js", [
  ["var WIDE = 240, HIGH = 160;", "var WIDE = 200, HIGH = 120;"],
  ["var REACH = 120;", "var REACH = 100;"],
  ["var LEVEL = 78;", "var LEVEL = 58;"],
]);
const Country = run("web/strata-country.js", [
  ["around: around,", "around: around, groundOf: groundOf, skinOf: skinOf, ROOMS: ROOMS,"],
], Lens);
const page = {};
new Function("window", "document", text("pieces.js") + text("dex.js"))(page, {});

const MODELS = Object.keys(Country.MODELS);
const PAD = 16;
const MAX_MAP_BYTES = JSON.parse(text("perf/budgets.json")).budgets.pictures;
const STM1_MAGIC = 0x314d5453; // "STM1" LE
const NONE_ID = 0xffffffff;
const SIGIL_ORDER = ["Sonus", "Somnus", "Gravitas", "Silentium", "Vigilia"];
const ASKS_CODE = { Sonus: 1, Somnus: 2, Gravitas: 3, Silentium: 4, Vigilia: 5 };
const KIND_CODE = { npc: 0, portal: 1, chest: 2, mark: 3, prop: 4, trace: 5 };
const PROP_MODELS = new Set(["table", "stall", "ringed_stone", "letters"]);
const MAP_IDS = [
  "doorstep", "doorstep_pier", "shallows", "cottage", "cairn_study",
  "grown", "conservatory", "stone", "loom_vault", "deep", "sky", "quiet_rim",
];
const ABILITY_MAP = {
  grown: { kind: 1, name: "Vine Step" },
  stone: { kind: 2, name: "Resonant Tap" },
  deep: { kind: 3, name: "Lantern Lure" },
};
const EXTRAS_CAP = 128;
const FIGURES_CAP = 32;
const BARRED_CAP = 16;

function fnv1a32(str) {
  let h = 2166136261 >>> 0;
  const buf = Buffer.from(str, "utf8");
  for (let i = 0; i < buf.length; i++) {
    h = Math.imul(h ^ buf[i], 16777619) >>> 0;
  }
  return h;
}

function record(fields) {
  const size = fields.reduce((n, [k]) => n + (k === "b" ? 1 : k === "h" ? 2 : 4), 0);
  const view = Buffer.alloc(size);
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

// Parse PNG 1-bit strips from web/views/<slug>.png once per species.
const stripCache = new Map();
function strip(slug) {
  if (stripCache.has(slug)) return stripCache.get(slug);
  const png = readFileSync(join(root, "web/views", slug + ".png"));
  const data = [];
  let wide = 0, high = 0;
  for (let at = 8; at < png.length;) {
    const long = png.readUInt32BE(at);
    const kind = png.toString("latin1", at + 4, at + 8);
    const body = png.subarray(at + 8, at + 8 + long);
    if (kind === "IHDR") {
      wide = body.readUInt32BE(0);
      high = body.readUInt32BE(4);
      assert.deepEqual([...body.subarray(8, 13)], [1, 0, 0, 0, 0], slug);
    }
    if (kind === "IDAT") data.push(body);
    at += 12 + long;
  }
  const raw = inflateSync(Buffer.concat(data));
  const row = wide / 8;
  const bits = Buffer.alloc(row * high);
  for (let y = 0; y < high; y++) {
    const filter = raw[y * (row + 1)];
    for (let x = 0; x < row; x++) {
      const a = x ? bits[y * row + x - 1] : 0;
      const b = y ? bits[(y - 1) * row + x] : 0;
      const c = x && y ? bits[(y - 1) * row + x - 1] : 0;
      const p = a + b - c;
      const near = [a, b, c].reduce((m, v) => Math.abs(p - v) < Math.abs(p - m) ? v : m, a);
      bits[y * row + x] = (raw[y * (row + 1) + 1 + x] + [0, a, b, (a + b) >> 1, near][filter]) & 0xff;
    }
  }
  const out = { wide, bits };
  stripCache.set(slug, out);
  return out;
}

const drawnCache = new Map();
function drawnOf(slug, side) {
  const key = `${slug}:${side}`;
  if (drawnCache.has(key)) return drawnCache.get(key);
  const { wide: n, bits } = strip(slug);
  const rgba = new Uint8Array(n * n * 4);
  for (let i = 0; i < n * n; i++) {
    const at = side * n * n + i;
    rgba[i * 4] = (bits[at >> 3] >> (7 - (at & 7))) & 1 ? 255 : 0;
  }
  const out = Country.cutOut(rgba, n);
  drawnCache.set(key, out);
  return out;
}

// Parse all species id->slug from blood/core/cast.blood and dynamic POSTS from blood/core/prose.blood.
const castSrc = text("blood/core/cast.blood");
const idToSlug = new Map();
for (const m of castSrc.matchAll(/Species\s*\{[^}]*?id:\s*(\d+)[^}]*?slug:\s*"([^"]+)"/gs)) {
  idToSlug.set(Number(m[1]), m[2]);
}
const slugSet = new Set(idToSlug.values());

const proseSrc = text("blood/core/prose.blood");
const mapPostsNpcs = new Map(MAP_IDS.map(id => [id, new Set()]));
const mapPostsProps = new Map(MAP_IDS.map(id => [id, new Set()]));
for (const m of proseSrc.matchAll(/Post\s*\{\s*map:\s*"([^"]+)",\s*id:\s*"([^"]+)",\s*species_id:\s*([^,]+),/g)) {
  const [, mid, eid, sp] = m;
  if (!mapPostsNpcs.has(mid)) continue;
  const t = sp.trim();
  if (t.startsWith(".Some(")) {
    const sid = Number(t.slice(6, -1));
    const slug = idToSlug.get(sid);
    assert.ok(slug, `unknown species id ${sid} in prose.blood`);
    mapPostsNpcs.get(mid).add(slug);
  } else {
    mapPostsProps.get(mid).add(eid);
  }
}

// Parse raw .map files (read-only) to find every static NPC, prop, trace, and portal.
function parseMapFile(mapId) {
  const src = text(`crates/strata-core/assets/maps/${mapId}.map`);
  const parts = src.split("---");
  const head = parts[0];
  const region = head.match(/^region:\s*(.+)$/m)[1].trim();
  const interior = head.match(/^interior:\s*(true|false)$/m)[1] === "true";
  const tiles = parts[1].trim().split("\n").map(l => l.trimEnd());
  const ents = (parts[2] || "").trim().split("\n").filter(Boolean);
  const npcs = new Set(mapPostsNpcs.get(mapId));
  const props = new Set(mapPostsProps.get(mapId));
  const traces = new Set();
  let hasPortals = false;
  let hasChests = false;
  for (const line of ents) {
    const toks = line.split(/\s+/);
    if (line.startsWith("N ")) {
      for (const tok of toks) if (slugSet.has(tok)) npcs.add(tok);
    } else if (line.startsWith("P ")) {
      hasPortals = true;
    } else if (line.startsWith("C ")) {
      hasChests = true;
    } else if (line.startsWith("T ")) {
      traces.add(toks[2]);
    }
  }
  return { id: mapId, region, interior, tiles, npcs: [...npcs].sort(), props: [...props].sort(), traces: [...traces].sort(), hasPortals, hasChests };
}

// Build one standalone STM1 map buffer.
function packMap(meta, journeyModels, journeyHasChests, journeyMarks) {
  const parts = [];
  let size = 0;
  function put(array) {
    const bytes = Buffer.from(array.buffer, array.byteOffset, array.byteLength);
    const at = size;
    const pad = -bytes.length & 3;
    parts.push(bytes, Buffer.alloc(pad));
    size += bytes.length + pad;
    return at;
  }
  function once(make) {
    const kept = new Map();
    return key => {
      if (!kept.has(key)) kept.set(key, make(key));
      return kept.get(key);
    };
  }
  // Reserve 216-byte header at offset 0.
  const header = Buffer.alloc(216);
  parts.push(header);
  size = 216;

  const grains = once(list => put(Buffer.concat(list.map(Buffer.from))));
  const cutAt = once(key => {
    const [name, side] = key.split(":");
    const cut = Country.cutOf(name, Number(side));
    const fields = [["u", cut.thin ? 1 : 0]];
    for (const { wide, high, tone, near } of cut) {
      const depth = Int8Array.from(near, d => Math.round(d * 90));
      assert.ok(near.every(d => Math.abs(d * 90) < 127.5));
      fields.push(["u", wide], ["u", high], ["u", put(tone)], ["u", put(depth)]);
    }
    return put(record(fields));
  });

  const paintKeys = new Map();
  const painted = [];
  function paintingCells(cells) {
    const key = Buffer.from(cells).toString("latin1");
    if (!paintKeys.has(key)) {
      paintKeys.set(key, painted.length);
      painted.push(put(cells));
    }
    return paintKeys.get(key);
  }
  function paintingFn(paint) {
    const cells = new Uint8Array(64 * 32);
    for (let v = 0; v < 32; v++) for (let u = 0; u < 64; u++) {
      const t = paint((u + 0.5) / 64, (v + 0.5) / 32);
      cells[v * 64 + u] = t <= 16 ? Math.max(0, Math.round(t)) : t;
    }
    return paintingCells(cells);
  }
  function standRec(s, used) {
    const model = s.span ? paintingFn(s.paint) : s.name ? MODELS.indexOf(s.name) : 0;
    assert.ok(model >= 0, `unknown model ${s.name}`);
    if (!s.span && s.name) used.add(s.name);
    return record([
      ["f", s.x], ["f", s.y], ["f", s.lift || 0], ["f", s.size || 0], ["f", s.shade || 0], ["f", s.sway || 0],
      ["f", s.x0 || 0], ["f", s.y0 || 0], ["f", s.x1 || 0], ["f", s.y1 || 0], ["f", s.low || 0], ["f", s.high || 0],
      ["h", model], ["b", (s.side || 0) & 15], ["b", s.crop ? 1 : 0],
      ["b", s.span ? 1 : 0], ["b", s.reads ? 1 : 0], ["b", s.span || s.name ? 0 : 1], ["b", 0],
    ]);
  }

  const used = new Set();
  const skins = [];
  const plots = [];
  const idxOf = (list, item) => {
    const i = list.indexOf(item);
    return i < 0 ? list.push(item) - 1 : i;
  };

  function makeTilesWithPlanks(planks) {
    if (meta.id !== "shallows" || planks === 0) return meta.tiles;
    const rows = meta.tiles.slice();
    const chars = rows[15].split("");
    for (let k = 0; k < planks; k++) chars[28 + k] = "=";
    rows[15] = chars.join("");
    return rows;
  }

  function surveyVariant(tiles, abilities) {
    const w = Country.survey({ id: meta.id, region: meta.region, interior: meta.interior, tiles }, abilities);
    const n = w.cols * w.rows;
    const floor = Uint16Array.from({ length: n }, (_, i) =>
      idxOf(plots, Country.groundOf(w, (i % w.cols) - PAD, ((i / w.cols) | 0) - PAD)));
    const first = new Uint16Array(n + 1);
    const stands = [];
    for (let i = 0; i < n; i++) {
      first[i] = stands.length;
      for (const s of w.stands[i] || []) stands.push(standRec(s, used));
    }
    first[n] = stands.length;
    assert.ok(stands.length < 65536);
    const standsOff = put(Buffer.concat(stands.length ? stands : [Buffer.alloc(4)]));
    const firstOff = put(first);
    const floorOff = put(floor);
    return { w, floorOff, firstOff, standsOff, standCount: stands.length };
  }

  const base = surveyVariant(meta.tiles, []);
  const w = base.w;
  const n = w.cols * w.rows;
  const land = Country.LANDS[w.land];
  const skin = Uint8Array.from({ length: n }, (_, i) => w.skin[i] ? idxOf(skins, w.skin[i]) : 255);
  const bed = Uint8Array.from({ length: n }, (_, i) =>
    w.at((i % w.cols) - PAD, ((i / w.cols) | 0) - PAD) === "Z" ? 1 : 0);
  const woodSkin = idxOf(skins, Country.skinOf("wood", w.land));
  const barredSkin = idxOf(skins, Country.skinOf("barred", w.land));

  // Ability variant (clear obstacles on grown/stone/deep)
  const ab = ABILITY_MAP[meta.id] || { kind: 0, name: null };
  let firstBlockedOff = base.firstOff, standsBlockedOff = base.standsOff;
  let firstClearOff = base.firstOff, standsClearOff = base.standsOff;
  if (ab.kind !== 0) {
    const cleared = surveyVariant(meta.tiles, [ab.name]);
    firstClearOff = cleared.firstOff;
    standsClearOff = cleared.standsOff;
  }

  // Plank variants (0..4) for shallows
  const plankFloors = [base.floorOff, base.floorOff, base.floorOff, base.floorOff, base.floorOff];
  const plankFirsts = [base.firstOff, base.firstOff, base.firstOff, base.firstOff, base.firstOff];
  const plankStands = [base.standsOff, base.standsOff, base.standsOff, base.standsOff, base.standsOff];
  if (meta.id === "shallows") {
    for (let p = 1; p <= 4; p++) {
      const pv = surveyVariant(makeTilesWithPlanks(p), []);
      plankFloors[p] = pv.floorOff;
      plankFirsts[p] = pv.firstOff;
      plankStands[p] = pv.standsOff;
    }
  }

  // Reserve dynamic models needed by stage() on this map.
  const needModel = name => {
    used.add(name);
    return MODELS.indexOf(name);
  };
  const mGatepost = (meta.hasPortals && !meta.interior) ? needModel("gatepost") : NONE_ID;
  const mChest = (meta.hasChests || journeyHasChests) ? needModel("chest") : NONE_ID;
  const mCairn = (!meta.interior || journeyMarks) ? needModel("cairn") : NONE_ID;
  const mTable = meta.props.includes("table") ? needModel("table") : NONE_ID;
  const mStall = meta.props.includes("stall") ? needModel("stall") : NONE_ID;
  const mRinged = meta.traces.includes("ringed_stone") ? needModel("ringed_stone") : NONE_ID;
  const mLetters = meta.traces.includes("letters") ? needModel("letters") : NONE_ID;
  for (const extraName of journeyModels) used.add(extraName);

  // Dynamic paints for portal bars and the 5 distinctive sigils.
  const pBar = paintingFn(() => 21); // INK
  const pSigils = SIGIL_ORDER.map(name => {
    const sigil = page.RastreusDex.SIGILS[name];
    return paintingFn((u, v) => {
      if (u < 0.05 || u > 0.95 || v < 0.05 || v > 0.95) return 21;
      const c = Math.floor((u - 0.14) / 0.72 * 7);
      const r = Math.floor((0.86 - v) / 0.72 * 7);
      return ((sigil[r] || "")[c] === "#") ? 21 : 20;
    });
  });

  // Pack 16-angle cuts for every model used on this map.
  const cuts = new Uint32Array(MODELS.length * 16);
  MODELS.forEach((name, m) => {
    if (used.has(name)) {
      for (let side = 0; side < 16; side++) cuts[m * 16 + side] = cutAt(`${name}:${side}`);
    }
  });

  const blockOff = put(w.block);
  const skinOff = put(skin);
  const bedOff = put(bed);
  const skinsOff = put(Uint32Array.from(skins, grains));
  const plotsOff = put(Uint32Array.from(plots, grains));
  const cutsOff = put(cuts);
  const paintsOff = put(Uint32Array.from(painted.length ? painted : [0]));

  const worldOff = put(record([
    ["i", w.cols], ["i", w.rows], ["u", w.inside ? 1 : 0],
    ["u", w.room === Country.ROOMS.conservatory ? 1 : w.room === Country.ROOMS.loom_vault ? 2 : 0],
    ["f", w.ceiling], ["f", w.top], ["f", w.inside ? 0 : land.air],
    ["u", w.inside ? 0 : 4 * Math.round(Math.min(16, land.air) / 4)],
    ["f", land.tide[0]], ["f", land.tide[1]], ["f", land.tide[2]], ["u", woodSkin],
    ["u", blockOff], ["u", skinOff], ["u", base.floorOff], ["u", bedOff], ["u", base.firstOff],
    ["u", base.standsOff], ["u", skinsOff], ["u", plotsOff], ["u", cutsOff], ["u", paintsOff],
  ]));

  // Pack all NPCs that can ever appear on this map (48 angles each).
  const figCache = new Map();
  const actorEntries = [];
  for (const slug of meta.npcs) {
    const views = [];
    for (let side = 0; side < 48; side++) {
      const key = `${slug}:${side}`;
      let packed = figCache.get(key);
      if (!packed) {
        const { n: fn, cells } = drawnOf(slug, side);
        const ink = new Uint32Array((fn * fn) / 32);
        const all = new Uint32Array((fn * fn) / 32);
        cells.forEach((c, i) => {
          if (c) all[i >> 5] |= 1 << (31 - (i & 31));
          if (c === 2) ink[i >> 5] |= 1 << (31 - (i & 31));
        });
        packed = record([["f", drawnOf(slug, side).bare], ["u", fn], ["u", put(ink)], ["u", put(all)]]);
        figCache.set(key, packed);
      }
      views.push(packed);
    }
    const viewsOff = put(Buffer.concat(views));
    const slugBuf = Buffer.from(slug, "utf8");
    const slugOff = put(slugBuf);
    actorEntries.push(record([["u", fnv1a32(slug)], ["u", slugOff], ["u", slugBuf.length], ["u", viewsOff]]));
  }
  const actorsOff = put(actorEntries.length ? Buffer.concat(actorEntries) : Buffer.alloc(4));

  // Mutable runtime buffers inside the map allocation.
  const extrasOff = put(Buffer.alloc(EXTRAS_CAP * 56));
  const figuresOff = put(Buffer.alloc(FIGURES_CAP * 28));
  const busyBytes = Math.ceil(n / 8);
  const busyOff = put(Buffer.alloc(busyBytes));
  const barredOff = put(Buffer.alloc(BARRED_CAP * 4));
  const tilesOff = put(Buffer.from(meta.tiles.join(""), "ascii"));
  const sceneOff = put(Uint32Array.from([
    worldOff, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    extrasOff, 0, figuresOff, 0, busyOff, barredOff, 0, barredSkin,
  ]));

  // Populate STM1 header at offset 0.
  let h = 0;
  h = header.writeUInt32LE(STM1_MAGIC, h);
  h = header.writeUInt32LE(sceneOff, h);
  h = header.writeUInt32LE(worldOff, h);
  h = header.writeInt32LE(w.cols, h);
  h = header.writeInt32LE(w.rows, h);
  h = header.writeUInt32LE(w.inside ? 1 : 0, h);
  h = header.writeInt32LE(meta.tiles[0].length, h);
  h = header.writeInt32LE(meta.tiles.length, h);
  h = header.writeUInt32LE(ab.kind, h);
  h = header.writeUInt32LE(firstBlockedOff, h);
  h = header.writeUInt32LE(standsBlockedOff, h);
  h = header.writeUInt32LE(firstClearOff, h);
  h = header.writeUInt32LE(standsClearOff, h);
  for (let p = 0; p < 5; p++) h = header.writeUInt32LE(plankFloors[p], h);
  for (let p = 0; p < 5; p++) h = header.writeUInt32LE(plankFirsts[p], h);
  for (let p = 0; p < 5; p++) h = header.writeUInt32LE(plankStands[p], h);
  h = header.writeUInt32LE(extrasOff, h);
  h = header.writeUInt32LE(EXTRAS_CAP, h);
  h = header.writeUInt32LE(figuresOff, h);
  h = header.writeUInt32LE(FIGURES_CAP, h);
  h = header.writeUInt32LE(busyOff, h);
  h = header.writeUInt32LE(busyBytes, h);
  h = header.writeUInt32LE(barredOff, h);
  h = header.writeUInt32LE(BARRED_CAP, h);
  h = header.writeUInt32LE(actorsOff, h);
  h = header.writeUInt32LE(actorEntries.length, h);
  h = header.writeUInt32LE(tilesOff, h);
  h = header.writeInt32LE(meta.id === "cottage" ? 9 : -1, h);
  h = header.writeInt32LE(meta.id === "cottage" ? 3 : -1, h);
  h = header.writeUInt32LE(mGatepost, h);
  h = header.writeUInt32LE(mChest, h);
  h = header.writeUInt32LE(mCairn, h);
  h = header.writeUInt32LE(mTable, h);
  h = header.writeUInt32LE(mStall, h);
  h = header.writeUInt32LE(mRinged, h);
  h = header.writeUInt32LE(mLetters, h);
  h = header.writeUInt32LE(pBar, h);
  for (let s = 0; s < 5; s++) h = header.writeUInt32LE(pSigils[s], h);
  assert.equal(h, 216);

  const buf = Buffer.concat(parts);
  assert.ok(buf.length <= MAX_MAP_BYTES, `${meta.id}.bin is ${buf.length} B, over 8 MB limit (${MAX_MAP_BYTES} B)`);
  return {
    buf,
    models: used,
    info: {
      id: meta.id,
      bytes: buf.length,
      actors: actorEntries.length,
      npcs: meta.npcs,
      plots: plots.length,
      skins: skins.length,
      stands: base.standCount,
      models_used: used.size,
      ability_kind: ab.kind,
    },
  };
}

// Replay tests/journey.json through web/strata.wasm to collect exact 213 poses (same selection as scenes.mjs).
const { exports: wasm } = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(join(root, "web/strata.wasm"))));
const told = key => Buffer.from(wasm.memory.buffer, wasm[`game_${key}_ptr`](), wasm[`game_${key}_len`]()).toString();
function tell(command) {
  const bytes = Buffer.from(JSON.stringify(command));
  const at = wasm.wasm_alloc(bytes.length);
  new Uint8Array(wasm.memory.buffer, at, bytes.length).set(bytes);
  assert.equal(wasm.game_step(at, bytes.length), 0);
  wasm.wasm_dealloc(at, bytes.length);
  return JSON.parse(told("view"));
}
function saved() {
  const length = wasm.game_save_prepare();
  return Buffer.from(Buffer.from(wasm.memory.buffer, wasm.game_save_ptr(), length));
}
wasm.game_init(42, 0);
const trace = JSON.parse(text("tests/journey.json"));
let was = JSON.parse(told("view"));
const walked = [];
const seenMaps = new Set();
for (const [turn, command] of trace.entries()) {
  const now = tell(command);
  const kind = command.NewRun ? "a new journey" : was.map.id !== now.map.id ? "a crossing" :
    was.mode === "overworld" && now.mode === "overworld" && command.Move ? "a step" :
    was.battle || now.battle ? "a battle" : was.dialogue || now.dialogue ? "a conversation" : "the rest";
  if (now.mode === "overworld") {
    if (!seenMaps.has(now.map.id)) walked.push({ now, way: now.facing.replace(/^./, c => c.toUpperCase()), first: true, turn });
    seenMaps.add(now.map.id);
    if (kind === "a step" && (was.player_x !== now.player_x || was.player_y !== now.player_y)) {
      walked.push({ now, way: command.Move, turn });
    }
  }
  was = now;
}
const COUNT = 60;
const picked = walked.filter((w, i) => w.first || i % Math.ceil(walked.length / COUNT) === 0);

// Ensure any NPC/model/chest/mark seen in picked poses is present in its map's metadata.
const mapExtraModels = new Map(MAP_IDS.map(id => [id, new Set()]));
const mapHasChests = new Map(MAP_IDS.map(id => [id, false]));
const mapHasMarks = new Map(MAP_IDS.map(id => [id, false]));
const mapMetas = new Map(MAP_IDS.map(id => [id, parseMapFile(id)]));
for (const { now } of picked) {
  const meta = mapMetas.get(now.map.id);
  for (const e of now.map.entities) {
    if (e.kind === "npc" && e.svg_file) {
      const slug = page.RastreusPieces.find(p => p.art === e.svg_file).id;
      if (!meta.npcs.includes(slug)) { meta.npcs.push(slug); meta.npcs.sort(); }
    }
    if (e.kind === "chest") mapHasChests.set(now.map.id, true);
    if (e.kind === "mark") mapHasMarks.set(now.map.id, true);
    if ((e.kind === "prop" || e.kind === "trace") && PROP_MODELS.has(e.id)) mapExtraModels.get(now.map.id).add(e.id);
  }
}

mkdirSync(join(outDir, "maps"), { recursive: true });
const mapManifest = [];
const mapModelSets = new Map();
for (const id of MAP_IDS) {
  const packed = packMap(mapMetas.get(id), mapExtraModels.get(id), mapHasChests.get(id), mapHasMarks.get(id));
  writeFileSync(join(outDir, "maps", `${id}.bin`), packed.buf);
  mapManifest.push(packed.info);
  mapModelSets.set(id, packed.models);
}

// Optional Rust Arm FNV-1a 32-bit hashes for hardware verification.
const rustHashes = hashesFile ? JSON.parse(readFileSync(hashesFile, "utf8")) : null;

// Build poses.bin: header (16 B) + table of 213 pose records (variable length, 4-byte aligned).
// Header: magic="STP1" (u32), pose_count (u32), map_count (u32), reserved (u32).
// Per pose entry (in exact scenes.mjs order, grouped index table at front):
//   entry_hdr (60 B):
//     0: map_idx (u16), 2: pose_kind (u8: 0=rest,1=step,2=turn), 3: reserved (u8)
//     4: global_idx (u32), 8: expected_fnv32 (u32), 12: record_len (u32, bytes of pose payload)
//   payload (48 + ent_count * 16 B):
//     0: player_x (i32), 4: player_y (i32), 8: ab_mask (u8), 9: planks (u8), 10: ent_count (u16)
//     12..48: eye (ex, ey, yaw, fx, fy, rx, ry, level, time as 9 x f32)
//     48..: ent_count x 16 B (kind u8, active u8, asks u8, pad u8, x i32, y i32, param u32)
const poseEntries = [];
// What `land.blood` stages, from the browser's view: the traveller, the eye and everything there.
function payloadOf(now, eye) {
  const abMask = (now.abilities.includes("Vine Step") ? 1 : 0)
    | (now.abilities.includes("Resonant Tap") ? 2 : 0)
    | (now.abilities.includes("Lantern Lure") ? 4 : 0);
  let planks = 0;
  if (now.map.id === "shallows") {
    for (let k = 0; k < 4; k++) {
      if ((now.map.tiles[15] || "")[28 + k] === "=") planks++;
      else break;
    }
  }
  const ents = [];
  for (const e of now.map.entities) {
    const kc = KIND_CODE[e.kind];
    if (kc === undefined) continue;
    let param = 0;
    if (kc === 0 && e.svg_file) {
      const slug = page.RastreusPieces.find(p => p.art === e.svg_file).id;
      param = fnv1a32(slug);
    } else if (kc === 4 || kc === 5) {
      param = PROP_MODELS.has(e.id) ? MODELS.indexOf(e.id) : NONE_ID;
    }
    ents.push(record([
      ["b", kc], ["b", e.active ? 1 : 0], ["b", e.asks ? (ASKS_CODE[e.asks] || 0) : 0], ["b", 0],
      ["i", e.x], ["i", e.y], ["u", param],
    ]));
  }
  return Buffer.concat([
    record([
      ["i", now.player_x], ["i", now.player_y], ["b", abMask], ["b", planks], ["h", ents.length],
      ["f", eye.x], ["f", eye.y], ["f", eye.yaw], ["f", eye.fx], ["f", eye.fy],
      ["f", eye.rx], ["f", eye.ry], ["f", eye.level], ["f", 1.7],
    ]),
    ...ents,
  ]);
}
const lives = []; // [map, 0 for a pose of the journey and 1 for the sweep, which, x, y, degrees, turn, payload]
let globalIdx = 0;
for (const { now, way, turn: turned } of picked) {
  const mapIdx = MAP_IDS.indexOf(now.map.id);
  const [sx, sy] = Lens.STEPS[way];
  let poseKind = 0;
  for (const [, back, turn] of [["at rest", 0, 0], ["in a step", 0.5, 0], ["in a turn", 0, -Math.PI / 4]]) {
    const yaw = Lens.yawOf(way) + turn;
    const [x, y] = [now.player_x - sx * back, now.player_y - sy * back];
    const payload = payloadOf(now, Lens.eyeAt(x, y, yaw));
    const expHash = rustHashes ? (rustHashes.fnv32[globalIdx] >>> 0) : 0;
    poseEntries.push({
      mapIdx,
      poseKind,
      globalIdx,
      expHash,
      payload,
    });
    lives.push([mapIdx, 0, globalIdx, x, y, Math.round(yaw * 180 / Math.PI), turned, payload]);
    globalIdx++;
    poseKind++;
  }
}

// Phase 15's sweep of the Doorstep, cut from the Rust shell that was timed on the console. It was
// timed where the opening's first battle has ended, so that is where it is taken from here.
const OPENED = 35;
const sweepSrc = text("playdate/src/game.rs");
const path = [...sweepSrc.match(/const PATH_POSES[^=]*= &\[([^;]*)\];/)[1].matchAll(/\((-?\d+), (-?\d+), (-?\d+)\)/g)]
  .map(m => [5, m[1] / 10, m[2] / 10, Number(m[3])]);
const benches = [...sweepSrc.matchAll(/b"bench_(\w+)\\0", ([\d.]+), ([\d.]+), ([\d.]+)\)/g)]
  .map(m => [["rest", "step", "turn"].indexOf(m[1]), Number(m[2]), Number(m[3]), Number(m[4])]);
const rounds = [...sweepSrc.matchAll(/b"sweep_(spawn|cast)\\0", ([\d.]+), ([\d.]+), \(j \* 15\)/g)]
  .flatMap(m => Array.from({ length: 24 }, (_, j) => [m[1] === "spawn" ? 3 : 4, Number(m[2]), Number(m[3]), j * 15]));
const sweep = [...benches, ...rounds, ...path];
assert.deepEqual([benches.length, rounds.length, path.length], [3, 48, 47], "phase 15's sweep has changed");

// The journey again, for the saves where all of that is.
const saves = new Map();
wasm.game_init(42, 0);
const wanted = new Set(lives.map(l => l[6]));
for (const [turn, command] of trace.entries()) {
  const now = tell(command);
  if (turn === OPENED - 1) {
    assert.equal(now.map.id, "doorstep");
    assert.equal(now.mode, "overworld");
    wanted.add(turn);
    sweep.forEach(([, x, y, degrees], i) => lives.push([
      MAP_IDS.indexOf(now.map.id), 1, i, x, y, degrees, turn, payloadOf(now, Lens.eyeAt(x, y, degrees * Math.PI / 180)),
    ]));
  }
  if (wanted.has(turn)) saves.set(turn, saved());
}
const whole = bytes => Buffer.concat([bytes, Buffer.alloc(-bytes.length & 3)]);
// live.bin: magic "LIV1" and how many. Then to each: map, kind, which, how long are the asking and the
// payload, and those two. The asking is what `pic_live_draw` takes.
lives.sort((a, b) => a[0] - b[0]);
writeFileSync(join(outDir, "live.bin"), Buffer.concat([record([["u", 0x3156494c], ["u", lives.length]]),
  ...lives.flatMap(([map, kind, which, x, y, degrees, turn, payload]) => {
    const asking = Buffer.concat([record([["f", x], ["f", y], ["f", degrees]]), saves.get(turn)]);
    return [record([["u", map], ["u", kind], ["u", which], ["u", asking.length], ["u", payload.length]]), whole(asking), payload];
  })]));
// sweep.bin, which goes to the console: magic "SWP1", how many, how long is the save and whether there
// are hashes. To each: x, y, degrees, tag and hash. Then the save. verify.py puts the hashes in.
const opened = saves.get(OPENED - 1);
writeFileSync(join(outDir, "sweep.bin"), Buffer.concat([
  record([["u", 0x31505753], ["u", sweep.length], ["u", opened.length], ["u", 0]]),
  ...sweep.map(([tag, x, y, degrees]) => record([["f", x], ["f", y], ["f", degrees], ["u", tag], ["u", 0]])), opened]));

// Sort pose entries by map_idx so hardware streams each map once (preserving globalIdx for Rust diff).
const orderedPoses = poseEntries.slice().sort((a, b) => a.mapIdx - b.mapIdx || a.globalIdx - b.globalIdx);
const poseChunks = [record([["u", 0x31505453], ["u", orderedPoses.length], ["u", MAP_IDS.length], ["u", rustHashes ? 1 : 0]])];
for (const p of orderedPoses) {
  poseChunks.push(record([
    ["h", p.mapIdx], ["b", p.poseKind], ["b", 0],
    ["u", p.globalIdx], ["u", p.expHash], ["u", p.payload.length],
  ]));
  poseChunks.push(p.payload);
}
writeFileSync(join(outDir, "poses.bin"), Buffer.concat(poseChunks));

const totalBytes = mapManifest.reduce((s, m) => s + m.bytes, 0);
const maxMap = mapManifest.reduce((a, b) => a.bytes >= b.bytes ? a : b);
const manifest = {
  maps: mapManifest,
  map_count: MAP_IDS.length,
  total_flash_bytes: totalBytes,
  max_map_id: maxMap.id,
  max_map_bytes: maxMap.bytes,
  budget_bytes: MAX_MAP_BYTES,
  poses: orderedPoses.length,
  has_rust_hashes: Boolean(rustHashes),
};
writeFileSync(join(outDir, "manifest.json"), JSON.stringify(manifest, null, 2) + "\n");
console.log(JSON.stringify({
  maps: MAP_IDS.length,
  poses: orderedPoses.length,
  total_flash_bytes: totalBytes,
  max_map: `${maxMap.id} (${maxMap.bytes} B)`,
  budget_ok: maxMap.bytes <= MAX_MAP_BYTES,
}));
