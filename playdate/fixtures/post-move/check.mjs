// Run from the root through sh blood/play/check-steps.sh.
import assert from "node:assert/strict";
import { execFileSync as run } from "node:child_process";
import { readFileSync as read, writeFileSync as write, mkdtempSync } from "node:fs";

const phone = process.argv.length > 2 ? await import("../../../ios/replay.mjs") : null;
const evidence = process.argv[4];
const out = "target/playdate/post-move/";
const dir = mkdtempSync(out + "run-") + "/";
const host = "target/blood/play/";
const disk = dir + "journey.json";
const bytes = 52 * 240;
const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(read("web/strata.wasm")));
w.game_init(42, 0);

function send(fn, data) {
  const p = w.wasm_alloc(data.length);
  Buffer.from(w.memory.buffer, p, data.length).set(data);
  const rc = fn(p, data.length);
  w.wasm_dealloc(p, data.length);
  assert.equal(rc, 0);
}

function region(frame, reference) {
  let bits = 0, left = 416, right = -1, top = 240, bottom = -1;
  for (let i = 0; i < bytes; i++) {
    const diff = frame[i] ^ reference[i];
    if (!diff) continue;
    for (let b = 0; b < 8; b++) if (diff & (128 >> b)) {
      const x = i % 52 * 8 + b, y = Math.floor(i / 52);
      bits++;
      left = Math.min(left, x);
      right = Math.max(right, x);
      top = Math.min(top, y);
      bottom = Math.max(bottom, y);
    }
  }
  return { bits, left, top, right, bottom };
}

const ways = ["Up", "Right", "Down", "Left"];
const failures = [];
let checks = 0;
function replay(checkpoint, look, legs, pose) {
  let input = read(out + "after-" + checkpoint + ".json");
  if (checkpoint === 11) {
    // Strip only these fields, preserving the exact 64-bit RNG state.
    const raw = input.toString().replace('"map_revision":1,', '').replace('"heard":[],', '');
    assert.equal(JSON.parse(raw).run.map_revision, undefined);
    assert.equal(JSON.parse(raw).run.heard, undefined);
    input = Buffer.from(raw);
  }
  const prefix = [];
  let frame, iosFrame;
  try {
    for (const [index, [key, direction, x, y, turn]] of legs.entries()) {
      const script = "A" + look + key;
      // Probe Save on an independent replay of each prefix so earlier probes
      // never change the frame under test. Only the full leg feeds the restart.
      let saved;
      for (let n = 1; n <= script.length; n++) {
        const part = script.slice(0, n);
        prefix.push(part.at(-1));
        if (n === 1) send(w.game_load, input);
        if (n === script.length) send(w.game_step, Buffer.from(JSON.stringify({ Move: ways[direction] })));
        const len = w.game_save_prepare();
        saved = Buffer.from(new Uint8Array(w.memory.buffer, w.game_save_ptr(), len));
        const result = run(out + "capture", [part], { input });
        frame = result.subarray(0, bytes);
        write(disk, input);
        run(host + "host-interchange", [host + "cartridge-assets", dir, "0", [...part, "SAVE"].join(",")]);
        const probes = [["Rust", result.subarray(bytes)], ["host", read(disk)]];
        if (phone) {
          const actual = phone.launch(input, part, [checkpoint, pose ?? "legacy", index, part].join("-"),
            index === 1 && n === script.length ? pose : undefined);
          probes.push(["iOS", actual.save]);
          iosFrame = actual.frame;
        }
        for (const [name, actual] of probes) {
          if (!saved.equals(actual)) {
            const at = saved.subarray(0, Math.min(saved.length, actual.length)).findIndex((v, i) => v !== actual[i]);
            throw Error(name + " save differs from Wasm at byte " + (at < 0 ? Math.min(saved.length, actual.length) : at));
          }
        }
        checks++;
      }
      const state = JSON.parse(saved);
      assert.deepEqual([state.seed, state.mode, state.player.map_id, state.player.x, state.player.y, state.turn],
        [42, "Overworld", "doorstep", x, y, turn]);
      if (index === 0) prefix.push("SAVE", "restart");
      input = saved;
    }
    if (pose !== undefined) {
      const file = pose + ".bin";
      write(dir + file, frame);
      const reference = read(new URL(file, import.meta.url));
      assert.equal(reference.length, bytes);
      assert.equal(frame.length, bytes);
      if (phone) {
        assert.equal(iosFrame.length, bytes);
        const diff = region(iosFrame, reference);
        write(evidence + "/" + pose + ".xor.json", JSON.stringify(diff));
        if (diff.bits) failures.push({ checkpoint, pose, prefix, source: "iOS", region: diff });
      }
      if (!frame.equals(reference)) {
        failures.push({ checkpoint, pose, prefix, region: region(frame, reference) });
        return;
      }
    }
    if (failures.some(f => f.prefix === prefix)) return;
    console.log(checkpoint, prefix.join(" "), legs.map(([, , x, y, t]) => `(${x},${y})@${t}`).join(" -> "),
      pose === undefined ? "legacy" : `pose ${pose} exact`);
  } catch (error) {
    failures.push({ checkpoint, pose, prefix, error: error.message });
  }
}

for (const [i, look] of ["LR", "R", "RR", "L"].entries()) {
  const [x, y] = [[9, 11], [8, 10], [9, 9], [10, 10]][i];
  replay(35, look, [["D", (i + 2) % 4, x, y, 35], ["U", i, 9, 10, 36]], 27 + 6 * i);
}
replay(11, "LR", [["U", 0, 5, 16, 11], ["D", 2, 5, 17, 12]]);
console.log(dir, checks, "save prefixes checked");
if (failures.length) {
  failures.sort((a, b) => a.prefix.length - b.prefix.length);
  write(dir + "failures.json", JSON.stringify(failures, null, 2));
  if (phone) write(evidence + "/failures.json", JSON.stringify(failures, null, 2));
  console.error(JSON.stringify(failures));
  process.exitCode = 1;
}
if (phone && !failures.length) {
  assert.equal(checks, 36);
  phone.launch(read(out + "after-35.json"), "profile", "profile");
}
