// The steps the touch lane took, given alone to the web, the cartridge and the Rust. The save
// the app left must be theirs to the byte, or some look, page or native sheet was told to the game.
//   trace.mjs DIR STEPS BUTTONS    DIR/app.json from the app, Up,Right,... and the same as presses
import assert from "node:assert/strict";
import { execFileSync as run } from "node:child_process";
import { mkdirSync, readFileSync as read, writeFileSync as write } from "node:fs";
import wasmHost from "../tests/wasm-host.js";

const [dir, steps, buttons] = process.argv.slice(2);
assert.match(steps, /^(Up|Right|Down|Left)(,(Up|Right|Down|Left)){3,}$/);
assert.match(buttons, /^[RUD]+$/);
const { step, save } = wasmHost();
let view = step({ NewRun: { seed: 42, echo: null } });
for (let i = 0; i < 40 && view.mode === "dialogue"; i++) view = step("Confirm");
assert.equal(view.mode, "overworld");
const landed = save();
for (const way of steps.split(",")) view = step({ Move: way });
const web = save();
assert.ok(!web.equals(landed));

const app = read(`${dir}/app.json`);
mkdirSync(`${dir}/cartridge`);
write(`${dir}/cartridge/journey.json`, landed);
const play = "target/blood/play/";
run(play + "host-interchange", [play + "cartridge-assets", `${dir}/cartridge`, "0", ["A", ...buttons, "SAVE"].join(",")]);
const rust = run("target/playdate/post-move/capture", ["A" + buttons], { input: landed }).subarray(52 * 240);
for (const [name, bytes] of [["web", web], ["cartridge", read(`${dir}/cartridge/journey.json`)], ["rust", rust]]) {
  write(`${dir}/${name}.json`, bytes);
  assert.ok(bytes.equals(app), `the app's save is not the ${name}'s`);
}
console.log(`${steps} by ${buttons}: ${app.length} bytes, the app = web = cartridge = Rust`);
