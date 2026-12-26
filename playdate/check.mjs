// Compare the Simulator's actual disk file with Wasm after the first battle.
import assert from "node:assert/strict";
import { readFileSync as read } from "node:fs";
const dir = "target/playdate/smoke/";
const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(read("web/strata.wasm")));
w.game_init(42, 0);
for (const cmd of JSON.parse(read("tests/journey.json")).slice(0, 35)) {
  const b = Buffer.from(JSON.stringify(cmd)), ptr = w.wasm_alloc(b.length);
  new Uint8Array(w.memory.buffer, ptr, b.length).set(b);
  assert.equal(w.game_step(ptr, b.length), 0);
  w.wasm_dealloc(ptr, b.length);
}
const n = w.game_save_prepare();
assert.ok(read(dir + "saved.json").equals(Buffer.from(w.memory.buffer, w.game_save_ptr(), n)),
  "Simulator save differs from the browser after the opening battle");
const frames = read(dir + "screens.bin"), stride = 52 * 240;
const screen = i => frames.subarray(i * stride, (i + 1) * stride);
// The keys as smoke.h presses them. A screen is what came of the key of the same number.
const keys = [...read("playdate/smoke.h", "utf8").match(/keys\[\] = ([^;]*);/)[1].matchAll(/"([^"]*)"/g)].map(m => m[1]).join("");
const alike = (a, b) => screen(a).equals(screen(b));
const row = (i, y) => screen(i).subarray(y * 52, y * 52 + 50);
// How many rows have both ink and paper in them, down to the plates of the window
const world = i => { let n = 0; for (let y = 0; y < 145; y++) n += new Set(row(i, y)).size > 1; return n; };
const talks = [...keys].map((_, i) => i).filter(i => [236, 237].every(y => row(i, y).subarray(1, 49).every(b => b === 0)) && row(i, 234).subarray(1, 49).every(b => b === 255));
assert.ok(talks.length >= 14, `only ${talks.length} screens have the window of a conversation`);
for (const i of talks) assert.ok(world(i) > 40, `screen ${i} is a conversation out of the world`);
// One picture throughout a talk, and the very country there is once Lophius Geode has moved out of the way
const met = talks.filter(i => i > 12), rows = Array.from({ length: 145 }, (_, y) => y);
for (const i of met) if (talks.includes(i + 1)) assert.ok(rows.every(y => row(i, y).equals(row(i + 1, y))), `the world moved between ${i} and ${i + 1}`);
const left = met.find(i => !talks.includes(i + 1)), sides = [[0, 16], [35, 50]];
assert.ok(rows.every(y => sides.every(([a, b]) => row(left, y).subarray(a, b).equals(row(left + 1, y + 46).subarray(a, b)))), "a conversation is over some other country");
assert.ok(!alike(0, 1) && !alike(12, 17), "the title, and a step");
const book = keys.indexOf("B++");
for (let i = book; i < book + 3; i++) assert.ok(!alike(i, i + 1), "the crank turns the book");
// Let go of, or turned by the buttons, her head comes to rest and stays there. The turn to the right
// ends 30 degrees short of the new way: 60 from the old, where the crank had left her before.
const square = book - 1, floats = [...keys.matchAll(/([><RL])\.\.\.\./g)].map(m => m.index);
assert.equal(floats.length, 4);
const rests = floats.map(i => i + 4);
rests.forEach((i, n) => {
  assert.ok(alike(i, i - 1) && !alike(i, square), `key ${floats[n]} does not leave her between two ways`);
  for (const [m, j] of rests.slice(0, n).entries()) assert.equal(alike(i, j), m === 0 && n === 2, `turns ${m} and ${n}`);
});
assert.ok(alike(floats[0], rests[0]) && alike(floats[1], rests[1]), "a head let go of moves by itself");
assert.ok(!alike(floats[2], rests[2]), "a turn by the buttons is not eased");
console.log(n, "save bytes match Wasm;", talks.length, "screens of talk in the world;", floats.length, "turns left floating");
