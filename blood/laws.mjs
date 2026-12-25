// Holds the Blood core and its shells to the laws of PLAYDATE.md that a machine can check.
//   node laws.mjs shell [other-shell...]
//
// Laws 1 & 10: the core calls nobody and asks for nothing but memory (no extern, clock, file,
// print or thread).
// Law 11: a shell names nothing of the core but `strata.seam` and the few plain types its
// functions take and give. Instruments (pilot, gate) are not passed here.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const PLAIN_TYPES = new Set([
  "strata.step.Command",
  "strata.battle.BattleAction",
  "strata.state.Dir",
  "strata.state.ActKind",
  "strata.state.ItemKind",
  "strata.state.TendKind",
  "strata.state.BattleOutcome",
  "strata.told.Cue",
  "strata.told.Event",
  "strata.told.StepResult",
]);

const FORBIDDEN_CORE = [
  { name: "extern", re: /\bextern\b/ },
  { name: "std.sys", re: /\bstd\.sys\b/ },
  { name: "std.os", re: /\bstd\.os\b/ },
  { name: "std.io", re: /\bstd\.io\b/ },
  { name: "std.fs", re: /\bstd\.fs\b/ },
  { name: "std.time", re: /\bstd\.time\b/ },
  { name: "std.net", re: /\bstd\.net\b/ },
  { name: "std.thread", re: /\bstd\.thread\b/ },
  { name: "std.env", re: /\bstd\.env\b/ },
  { name: "std.process", re: /\bstd\.process\b/ },
  { name: "print", re: /\b(?:e?print(?:ln)?)\s*\(/ },
];

/** Strip `//` line comments and string literals so docstrings do not trigger false positives. */
function codeOnly(src) {
  let out = "";
  let i = 0;
  while (i < src.length) {
    if (src[i] === "/" && src[i + 1] === "/") {
      while (i < src.length && src[i] !== "\n") i++;
      continue;
    }
    if (src[i] === '"') {
      out += '""';
      i++;
      while (i < src.length && src[i] !== '"') {
        if (src[i] === "\\") i++;
        i++;
      }
      i++;
      continue;
    }
    out += src[i++];
  }
  return out;
}

const here = new URL(".", import.meta.url).pathname;

// 1. Laws 1 & 10: pure memory core (non-test files in blood/core/).
const coreDir = join(here, "core");
const coreFiles = readdirSync(coreDir).filter(f => f.endsWith(".blood") && f !== "package.blood" && f !== "core_tests.blood");
assert.ok(coreFiles.length >= 20, "expected the core sources");
const coreHits = [];
for (const file of coreFiles) {
  const code = codeOnly(readFileSync(join(coreDir, file), "utf8"));
  for (const { name, re } of FORBIDDEN_CORE) {
    if (re.test(code)) coreHits.push(`core/${file}: ${name}`);
  }
}
assert.deepEqual(coreHits, [], `core breaks laws 1/10: ${coreHits.join(", ")}`);

// 2. Law 11: each shell package named on argv reaches the core through `strata.seam` alone.
const shells = process.argv.slice(2);
assert.ok(shells.length > 0, "usage: node laws.mjs SHELL...");
const shellHits = [];
for (const shell of shells) {
  const dir = join(here, shell);
  const files = readdirSync(dir).filter(f => f.endsWith(".blood") && f !== "package.blood");
  assert.ok(files.length > 0, `no .blood files in ${shell}`);
  let usesSeam = false;
  for (const file of files) {
    const code = codeOnly(readFileSync(join(dir, file), "utf8"));
    if (code.includes("strata.seam.")) usesSeam = true;
    for (const m of code.matchAll(/\bstrata\.([A-Za-z_][A-Za-z0-9_]*)\.([A-Za-z_][A-Za-z0-9_]*)/g)) {
      const ns = m[1];
      const full = `strata.${ns}.${m[2]}`;
      if (ns === "seam" || PLAIN_TYPES.has(full)) continue;
      shellHits.push(`${shell}/${file}: ${full}`);
    }
  }
  assert.ok(usesSeam, `${shell} never names strata.seam`);
}
assert.deepEqual(shellHits, [], `shell breaks law 11: ${shellHits.join(", ")}`);

console.log(JSON.stringify({ core_files: coreFiles.length, shells, ok: true }));
