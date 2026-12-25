#!/usr/bin/env node
/* Cut the Doorstep opening view (200x120 cell tones) for the playdate-blood shape proof.
 *
 * Usage:
 *   node blood/playdate-spike/fixture.mjs <SourceDir> <RefFrameBin>
 *
 * Reads web/strata.wasm, web/strata-lens.js, web/strata-country.js, pieces.js, dex.js
 * and tests/journey.json without modifying any of them. Steps to Doorstep arrival
 * (5, 17, 0 deg — the exact `bench_rest` pose used by PLAYDATE.md) and writes:
 *   <SourceDir>/shore.bin   64-byte header + 24,000 tone bytes (0..16, 20=PAPER, 21=INK, 22=WARM)
 *   <RefFrameBin>           12,480-byte reference 1-bit Playdate framebuffer (52x240, MSB-first, 1=white)
 * Also copies Roobert-10-Bold into <SourceDir> and generates Slice 1's launcher card.
 */
import assert from "node:assert/strict";
import { copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { generateLauncher } from "../../playdate/card.mjs";

const ROOT = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const text = (f) => readFileSync(join(ROOT, f), "utf8");

function loadModule(file, changes, need) {
  let source = text(file);
  for (const [from, to] of changes) {
    assert.equal(source.split(from).length, 2, `${file} expected exactly one occurrence of: ${from}`);
    source = source.replace(from, to);
  }
  const mod = { exports: {} };
  new Function("module", "require", source)(mod, () => need);
  return mod.exports;
}

const [sourceDir, refFramePath] = process.argv.slice(2);
if (!sourceDir || !refFramePath) {
  console.error("usage: node blood/playdate-spike/fixture.mjs <SourceDir> <RefFrameBin>");
  process.exit(2);
}
mkdirSync(sourceDir, { recursive: true });
mkdirSync(dirname(refFramePath), { recursive: true });

// Same 200x120 Playdate window as perf/playdate/scenes.mjs.
const Lens = loadModule("web/strata-lens.js", [
  ["var WIDE = 240, HIGH = 160;", "var WIDE = 200, HIGH = 120;"],
  ["var REACH = 120;", "var REACH = 100;"],
  ["var LEVEL = 78;", "var LEVEL = 58;"],
]);
const Country = loadModule("web/strata-country.js", [
  ["around: around,", "around: around, tones: function () { return tone; },"],
], Lens);
const page = {};
new Function("window", "document", text("pieces.js") + text("dex.js"))(page, {});

// Step web/strata.wasm to Doorstep arrival using tests/journey.json.
const { exports: wasm } = new WebAssembly.Instance(
  new WebAssembly.Module(readFileSync(join(ROOT, "web/strata.wasm")))
);
const told = (key) =>
  Buffer.from(wasm.memory.buffer, wasm[`game_${key}_ptr`](), wasm[`game_${key}_len`]()).toString();
const tell = (cmd) => {
  const bytes = Buffer.from(JSON.stringify(cmd));
  const at = wasm.wasm_alloc(bytes.length);
  new Uint8Array(wasm.memory.buffer, at, bytes.length).set(bytes);
  assert.equal(wasm.game_step(at, bytes.length), 0);
  wasm.wasm_dealloc(at, bytes.length);
  return JSON.parse(told("view"));
};

wasm.game_init(42, 0);
const trace = JSON.parse(text("tests/journey.json"));
let now = null;
for (const cmd of trace) {
  now = tell(cmd);
  if (now.mode === "overworld") break;
}
assert.equal(now.map.id, "doorstep");

// Match playdate/src/land.rs `prepare` at exact bench_rest pose (5, 17, 0 deg).
const heading = "Up";
const eye = Lens.eyeAt(now.player_x, now.player_y, Lens.yawOf(heading), Lens.LEVEL);
const tileAt = (x, y) => {
  const row = now.map.tiles[y];
  return row ? row[x] || "#" : "#";
};
const barred = [];
const extras = [];
const busy = new Set([`${now.player_x},${now.player_y}`]);
for (const e of now.map.entities) {
  if (e.active && e.kind !== "portal" && e.kind !== "trace") busy.add(`${e.x},${e.y}`);
  if (Math.abs(e.x - now.player_x) > Lens.FAR || Math.abs(e.y - now.player_y) > Lens.FAR) continue;
  if (e.kind === "portal") {
    const way = now.map.interior || tileAt(e.x, e.y) === "d";
    if (!way) extras.push(...Country.landing(e.x, e.y));
    if (!e.active) {
      if (tileAt(e.x, e.y) === "d") barred.push([e.x, e.y]);
      extras.push(...Country.shut(now.map, e.x, e.y, e.asks && page.RastreusDex?.SIGILS?.[e.asks]));
    }
  } else if (e.active) {
    const on = Country.perch(now.map, e.x, e.y);
    const name = { chest: "chest", mark: "cairn", prop: e.id, trace: e.id }[e.kind];
    extras.push({
      name,
      x: on.x,
      y: on.y,
      side: 0,
      size: 1,
      shade: e.kind === "trace" ? 0 : e.kind === "npc" ? 0.17 : 0.24,
    });
  }
}

Country.look({ map: now.map, abilities: now.abilities, eye, time: 0, extras, busy, barred });
const tones = Country.tones();
assert.equal(tones.length, 200 * 120);

const header = Buffer.alloc(64);
header.write("STR0", 0, "ascii");
header.write(now.map.name.slice(0, 31), 4, "utf8");
header.writeInt32LE(now.player_x, 36);
header.writeInt32LE(now.player_y, 40);
header.writeInt32LE(now.hp, 44);
header.writeInt32LE(now.max_hp, 48);
header.writeInt32LE(now.sp, 52);
header.writeInt32LE(now.max_sp, 56);
header.writeInt32LE(now.map.entities.filter((e) => e.active && e.kind === "npc").length, 60);

const shoreBuf = Buffer.concat([header, Buffer.from(tones.buffer, tones.byteOffset, tones.byteLength)]);
writeFileSync(join(sourceDir, "shore.bin"), shoreBuf);

// Reference 52x240 1-bit framebuffer (2x2 doubled, slip = 0, 1 = white, 0 = black).
const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
const STRIDE = 52;
const ref = Buffer.alloc(STRIDE * 240, 0xff);
for (let y = 0; y < 120; y++) {
  const rowOff = y * 2 * STRIDE;
  const line = (y & 3) * 4;
  for (let b = 0; b < 50; b++) {
    let byte = 0;
    for (let k = 0; k < 4; k++) {
      const x = b * 4 + k;
      const t = tones[y * 200 + x];
      const dark = t <= 16 ? BAYER[line + (x & 3)] < t : t === 21 || t === 22;
      if (!dark) byte |= 3 << (6 - k * 2);
    }
    ref[rowOff + b] = byte;
    ref[rowOff + STRIDE + b] = byte;
  }
}
writeFileSync(refFramePath, ref);

// Copy Roobert-10-Bold from Playdate SDK and generate launcher card art.
const sdk = process.env.PLAYDATE_SDK_PATH || join(process.env.HOME, "Developer/PlaydateSDK");
const fontDir = join(sdk, "Resources/Fonts/Roobert");
copyFileSync(join(fontDir, "Roobert-10-Bold.fnt"), join(sourceDir, "Roobert-10-Bold.fnt"));
for (const entry of readdirSync(fontDir)) {
  if (entry.startsWith("Roobert-10-Bold-table-") && entry.endsWith(".png")) {
    copyFileSync(join(fontDir, entry), join(sourceDir, entry));
  }
}
generateLauncher(sourceDir);

console.log(
  `wrote ${join(sourceDir, "shore.bin")} (${shoreBuf.length} B: ${now.map.name} at (${now.player_x},${now.player_y}), HP ${now.hp}/${now.max_hp}, SP ${now.sp}/${now.max_sp}) and ${refFramePath} (${ref.length} B)`
);
