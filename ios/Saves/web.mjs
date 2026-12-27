// The web's own binary, for ios/saves-app.sh.
//   web.mjs make DIR      the lane's play, save by save, and a late journey
//   web.mjs open FILE...  opens each and writes it back, the same to the byte
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import wasmHost from "../../tests/wasm-host.js";

const root = new URL("../../", import.meta.url).pathname;
const { init, load, step, save } = wasmHost();

const [what, ...rest] = process.argv.slice(2);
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
  init(42, 0);
  const journey = JSON.parse(readFileSync(join(root, "tests/journey.json")));
  for (const cmd of journey.slice(0, 4062)) view = step(cmd);
  assert.equal(view.mode, "overworld");
  keep("late");
} else {
  assert.equal(what, "open");
  assert.ok(rest.length > 0);
  for (const file of rest) {
    const bytes = readFileSync(file);
    assert.equal(load(bytes), 0);
    assert.ok(save().equals(bytes), `${file} came back changed`);
  }
}
