// Driven by the return-step oracle. Only touch our dedicated probe container.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync as read, writeFileSync as write, unlinkSync } from "node:fs";

const [id, bundle, dir] = process.argv.slice(2);
assert.equal(bundle, "com.rastreus.strata.probe");
function sim(...args) {
  const command = ["simctl", ...args];
  appendFileSync(dir + "/commands.jsonl", JSON.stringify(["xcrun", ...command]) + "\n");
  return execFileSync("xcrun", command, { encoding: "utf8", timeout: 30000 }).trim();
}
const home = sim("get_app_container", id, bundle, "data");
const disk = home + "/Library/Application Support/Journey/";
const docs = home + "/Documents/";
mkdirSync(disk, {recursive: true});
const sleep = ms => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
function awaitFile(name, start) {
  while (!existsSync(docs + name)) {
    if (performance.now() - start > 30000) throw Error("Timeout awaiting " + name);
    sleep(10);
  }
  return read(docs + name);
}

export function launch(input, part, label, pose) {
  const base = dir + "/" + label;
  appendFileSync(dir + "/status", new Date().toISOString() + " replay " + label + "\n");
  for (const path of [disk + "new.tmp", disk + "old.tmp",
    ...["ready", "done", "country.bin", "composed.bin", "trace.tsv", "peak-bytes"].map(f => docs + f)]) {
    if (existsSync(path)) unlinkSync(path);
  }
  write(base + ".input", input);
  write(disk + "journey.json", input);
  const start = performance.now();
  sim("launch", "--terminate-running-process", "--stdout=" + base + ".out", "--stderr=" + base + ".err", id, bundle, part);
  try {
    if (part === "profile") {
      awaitFile("ready", start);
      write(dir + "/cold-ms", String(performance.now() - start));
      for (const name of ["trace.tsv", "peak-bytes"]) write(dir + "/" + name, awaitFile(name, start));
      return;
    }
    assert.equal(awaitFile("done", start).toString(), part);
    const save = read(disk + "journey.json");
    write(base + ".save", save);
    if (pose === undefined) return { save };
    const frame = read(docs + "country.bin");
    write(dir + "/" + pose + ".bin", frame);
    write(dir + "/" + pose + ".composed", read(docs + "composed.bin"));
    sleep(600);
    sim("io", id, "screenshot", dir + "/" + pose + ".png");
    return { save, frame };
  } finally {
    try { sim("terminate", id, bundle); }
    catch (error) { console.error("Probe already exited or unavailable", error.message); }
  }
}
