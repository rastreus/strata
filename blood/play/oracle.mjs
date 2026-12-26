// The journey the rehearsal plays, and the Rust's word on what came of it.
//
//   node blood/play/oracle.mjs journey OUT.bin       tests/journey.json, two bytes to a command
//   node blood/play/oracle.mjs check rehearsal.log   each save in the log against web/strata.wasm
//   node blood/play/oracle.mjs saves DIR 700 1300    the browser's saves after so many commands
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = new URL("../../", import.meta.url).pathname;
const [what, file, ...rest] = process.argv.slice(2);
const journey = JSON.parse(readFileSync(join(root, "tests/journey.json")));

const WAYS = ["Up", "Right", "Down", "Left"], ACTS = ["Inspect", "Listen", "Offer", "Mirror", "Soothe"];
function pair(cmd) {
  const at = (list, name) => { const i = list.indexOf(name); assert.ok(i >= 0, name); return i; };
  if (cmd === "Confirm") return [1, 0];
  if (cmd === "Cancel") return [8, 0];
  if ("NewRun" in cmd) { assert.deepEqual(cmd.NewRun, { seed: 42, echo: null }); return [0, 0]; }
  if ("Move" in cmd) return [2, at(WAYS, cmd.Move)];
  if ("Select" in cmd) return [3, cmd.Select];
  if ("Lead" in cmd) return [7, cmd.Lead];
  const b = cmd.BattleAction;
  if (b === "Befriend") return [5, 0];
  if (b.Act) return [4, at(ACTS, b.Act)];
  assert.deepEqual(b, { Item: "Tidestone" });
  return [6, 0];
}

const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(join(root, "web/strata.wasm"))));
const save = () => { const n = w.game_save_prepare(); return Buffer.from(w.memory.buffer, w.game_save_ptr(), n); };
function step(cmd) {
  const b = Buffer.from(JSON.stringify(cmd)), ptr = w.wasm_alloc(b.length);
  new Uint8Array(w.memory.buffer, ptr, b.length).set(b);
  assert.equal(w.game_step(ptr, b.length), 0);
  w.wasm_dealloc(ptr, b.length);
}

if (what === "saves") {
  w.game_init(42, 0);
  journey.forEach((cmd, i) => {
    step(cmd);
    if (rest.includes(String(i + 1))) writeFileSync(join(file, `after-${i + 1}.json`), save());
  });
} else if (what === "journey") {
  const out = Buffer.alloc(4 + journey.length * 2);
  out.writeUInt32LE(journey.length, 0);
  journey.forEach((cmd, i) => out.set(pair(cmd), 4 + i * 2));
  writeFileSync(file, out);
  console.log(JSON.stringify({ commands: journey.length }));
} else if (what === "check") {
  const lines = readFileSync(file, "utf8").split("\n").filter(Boolean).map(line => {
    const [name, ...said] = line.split(" ");
    return { name, ...Object.fromEntries(said.map(s => { const i = s.indexOf("="); return [s.slice(0, i), s.slice(i + 1)]; })) };
  });
  const stuck = lines.find(l => l.name === "STUCK");
  assert.ok(!stuck, `the rehearsal stopped: ${JSON.stringify(stuck)}`);
  const end = lines.find(l => l.name === "end");
  assert.ok(end, "the rehearsal did not come to its end");

  const fnv = bytes => { let h = 2166136261; for (const b of bytes) h = Math.imul(h ^ b, 16777619) >>> 0; return h; };
  const at = new Map();
  for (const l of lines) if (l.name === "save" || l.name === "sum") at.set(+l.told, [...at.get(+l.told) || [], l]);
  let told = 0, saves = 0, sums = 0;
  const maps = new Set();
  w.game_init(42, 0);
  for (const cmd of journey) {
    step(cmd);
    told++;
    const here = at.get(told);
    if (!here) continue;
    const rust = save(), sum = fnv(rust);
    for (const l of here) {
      assert.equal(+l.sum, sum, `after ${told} commands the journey is not the Rust's`);
      if (l.name === "sum") { sums++; continue; }
      assert.equal(+l.again, sum, `the save after ${told} commands did not come back from the disk`);
      assert.equal(+l.bytes, rust.length);
      maps.add(l.map);
      saves++;
    }
    at.delete(told);
  }
  assert.equal(at.size, 0, `there are saves the journey does not come to: ${[...at.keys()]}`);
  assert.equal(+end.told, journey.length);
  assert.equal(+end.wrong, 0);
  assert.equal(+end.leaked, 0, "the heap grew from one round to the next");
  // The country is drawn for somebody new to it, and is let be from line to line
  assert.ok(+end.for_talk > 0 && end.for_talk * 4 < lines.filter(l => l.name === "times" && l.group === "1").flatMap(l => l.ms.split(",").filter(Boolean)).reduce((n, b) => n + +b.split(":")[1], 0),
    `the country was drawn ${end.for_talk} times for talk`);
  assert.ok(maps.size >= 10, `only ${maps.size} maps have a save`);
  const rounds = lines.filter(l => l.name === "round");
  assert.equal(rounds.length, 15);

  const NAMES = ["country", "talk", "battle", "book", "title and ending", "a command that saves", "a map read"];
  const times = {};
  for (const l of lines) if (l.name === "times" && l.ms) {
    const bins = l.ms.split(",").filter(Boolean).map(s => s.split(":").map(Number));
    const n = bins.reduce((a, [, c]) => a + c, 0);
    let seen = 0, median = 0;
    for (const [ms, c] of bins) if ((seen += c) * 2 >= n) { median = ms; break; }
    times[NAMES[+l.group]] = { updates: n, median_ms: median, worst_ms: +(l.worst / 1000).toFixed(1) };
  }
  const report = {
    told: +end.told, presses: +end.presses, updates: +end.updates, mode: end.mode, turn: +end.turn, beats: +end.beats,
    saves_read_back: saves, sums, maps: maps.size, rounds: rounds.length, leaked: +end.leaked, screens: +end.screens, drawn: +end.drawn, drawn_for_talk: +end.for_talk,
    live: [...new Set(rounds.map(l => +l.live))], times,
  };
  if (rest[0]) writeFileSync(rest[0], JSON.stringify(report, null, 1) + "\n");
  console.log(JSON.stringify(report, null, 1));
} else assert.fail("usage: oracle.mjs journey|check|saves FILE");
