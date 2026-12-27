// The web's own binary, for ios/saves-app.sh.
//   web.mjs make DIR      the lane's play, save by save, and a late journey
//   web.mjs open FILE...  opens each and writes it back, the same to the byte
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = new URL("../../", import.meta.url).pathname;
const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(join(root, "web/strata.wasm"))));
const give = (call, bytes) => {
  const p = w.wasm_alloc(bytes.length);
  new Uint8Array(w.memory.buffer, p, bytes.length).set(bytes);
  const rc = call(p, bytes.length);
  w.wasm_dealloc(p, bytes.length);
  assert.equal(rc, 0);
};
const read = k => {
  const n = k === "save" ? w.game_save_prepare() : w[`game_${k}_len`]();
  return Buffer.from(w.memory.buffer, w[`game_${k}_ptr`](), n);
};
const save = () => Buffer.from(read("save"));
const step = cmd => { give(w.game_step, Buffer.from(JSON.stringify(cmd))); return JSON.parse(read("view")); };

const [what, ...rest] = process.argv.slice(2);
w.game_init(42, 0);
if (what === "make") {
  mkdirSync(rest[0], { recursive: true });
  const keep = name => writeFileSync(join(rest[0], `${name}.json`), save());
  let view = step({ NewRun: { seed: 583384, echo: null } });
  for (let i = 0; i < 40 && view.mode === "dialogue"; i++) view = step("Confirm");
  assert.equal(view.mode, "overworld");
  step({ Move: "Up" });
  step({ Move: "Right" });
  keep("saved");
  step({ Move: "Up" });
  keep("left");
  w.game_init(42, 0);
  const journey = JSON.parse(readFileSync(join(root, "tests/journey.json")));
  for (const cmd of journey.slice(0, 4062)) view = step(cmd);
  assert.equal(view.mode, "overworld");
  keep("late");
} else {
  assert.equal(what, "open");
  assert.ok(rest.length > 0);
  for (const file of rest) {
    const bytes = readFileSync(file);
    give(w.game_load, bytes);
    assert.ok(save().equals(bytes), `${file} came back changed`);
  }
}
