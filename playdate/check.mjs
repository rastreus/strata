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
assert.ok(!screen(0).equals(screen(1)));
assert.ok(!screen(11).equals(screen(12)));
assert.ok(!screen(11).equals(screen(17)));
assert.ok(!screen(34).equals(screen(39)));
assert.ok(!screen(59).equals(screen(60)));
assert.ok(!screen(60).equals(screen(61)));
assert.ok(!screen(63).equals(screen(65)));
assert.ok(!screen(65).equals(screen(69)));
console.log(n, "save bytes match Wasm");
