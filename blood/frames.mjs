// Holds the device build of the gate to the console's stack: every function that can be
// reached takes 2,000 bytes at most, no chain of calls takes over 6 KB, and none can reach
// itself. Usage: frames.mjs DIR ENTRY [--deepest=BYTES] [--exports=PREFIX] [DESK...], where DIR
// has the Arm objects and clang's .su files, and DESK are what ENTRY calls that a console never
// does. A whole cartridge may go deeper than the core. What is exported under PREFIX counts as
// called by ENTRY, whose own calls after one that is sure to fail are not in the build. PLAYDATE.md
// says why there is a limit.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const SHARED = JSON.parse(readFileSync(new URL("../perf/budgets.json", import.meta.url), "utf8")).budgets;
const MOST = SHARED.one_stack;
const [dir, entry, ...rest] = process.argv.slice(2);
const desk = rest.filter(word => !word.startsWith("--"));
const option = name => rest.find(word => word.startsWith(`--${name}=`))?.split("=")[1];
const DEEPEST = Number(option("deepest") ?? SHARED.stack);
assert.ok(DEEPEST > 0, "--deepest wants a number of bytes");
const plain = name => name.replace(/\$[0-9a-f]{32}/, "").replace(/^blood\$(?:\w+_(?=\w+\.))?/, "");
const files = readdirSync(dir);
const frames = new Map();
for (const file of files.filter(f => f.endsWith(".su"))) {
  for (const line of readFileSync(join(dir, file), "utf8").trim().split("\n")) {
    if (!line) continue;
    const [where, bytes, kind] = line.split("\t");
    assert.equal(kind, "static", `${where} has a frame of no fixed size`);
    frames.set(where.slice(where.indexOf(":") + 1), Number(bytes));
  }
}

// Before linking, a call shows its own function as the target and the true one in the
// relocation on the next line. A branch with no such line means what it says.
const calls = new Map();
const objects = files.filter(f => f.endsWith(".o")).map(f => join(dir, f));
const code = execFileSync("arm-none-eabi-objdump", ["-dr", "--no-show-raw-insn", ...objects], { encoding: "utf8", maxBuffer: 1 << 30 });
let at = null;
let said = null;
for (const line of code.split("\n")) {
  const reloc = line.match(/R_ARM_THM_(?:CALL|JUMP24|JUMP19|JUMP11)\s+(\S+)/);
  if (reloc) said = reloc[1];
  if (said) calls.get(at).add(said);
  // clang calls through a register when it calls often. Any address taken counts as a call.
  const taken = line.match(/R_ARM_(?:ABS32|REL32)\s+(\S+)/);
  if (taken && frames.has(taken[1])) calls.get(at).add(taken[1]);
  said = null;
  if (reloc) continue;
  const head = line.match(/^[0-9a-f]+ <(.+)>:$/);
  if (head) {
    at = head[1];
    if (!calls.has(at)) calls.set(at, new Set());
    continue;
  }
  // A plain branch to the top of its own function is a loop, and `bl` is a call.
  const near = line.match(/\t(b[a-z.]*)\t[0-9a-f]+ <([^+>]+)>/);
  if (near && (near[1] === "bl" || near[2] !== at)) said = near[2];
}

const main = [...frames.keys()].find(name => plain(name) === entry);
assert.ok(main, `no ${entry} in ${dir}`);
if (option("exports")) {
  const given = [...calls.keys()].filter(name => /^\w+$/.test(name) && name.startsWith(option("exports")));
  assert.ok(given.length, `nothing is exported as ${option("exports")}`);
  for (const name of given) calls.get(main).add(name);
}
// Depth first, the hard way round, since this file may not lean on what it forbids.
const deepest = new Map();
const open = new Set([main]);
const stack = [[main, [...calls.get(main)]]];
const loops = [];
while (stack.length) {
  const [name, left] = stack.at(-1);
  const next = left.pop();
  if (next === undefined) {
    let best = { bytes: 0, way: [] };
    for (const to of calls.get(name) ?? []) {
      const below = deepest.get(to);
      if (below && below.bytes > best.bytes) best = below;
    }
    deepest.set(name, { bytes: (frames.get(name) ?? 0) + best.bytes, way: [name, ...best.way] });
    open.delete(name);
    stack.pop();
  } else if (open.has(next)) {
    loops.push(`${plain(name)} -> ${plain(next)}`);
  } else if (!deepest.has(next)) {
    open.add(next);
    stack.push([next, [...(calls.get(next) ?? [])]]);
  }
}
// The entry itself never runs on the console.
const reached = [...deepest.keys()].filter(name => name !== main && frames.has(name));
const wide = reached.filter(name => frames.get(name) > MOST).map(name => `${plain(name)} ${frames.get(name)}`);
const largest = reached.sort((a, b) => frames.get(b) - frames.get(a)).slice(0, 8);
const atDesk = name => desk.includes(plain(name));
const [aside, played] = [true, false].map(at => [...calls.get(main)].filter(to => atDesk(to) === at)
  .map(to => deepest.get(to)).sort((a, b) => b.bytes - a.bytes));
assert.equal(aside.length, desk.length, "the entry does not call all of that");
const way = played[0];
console.log(JSON.stringify({
  functions: reached.length,
  largest: Object.fromEntries(largest.map(name => [plain(name), frames.get(name)])),
  deepest: way.bytes, way: way.way.map(name => `${plain(name)} ${frames.get(name) ?? "?"}`),
  desk: aside[0]?.bytes, loops,
}, null, 1));
assert.ok(reached.length > 100, "the entry reaches too little to judge");
assert.deepEqual(wide, [], `over ${MOST} bytes of stack`);
assert.ok(way.bytes <= DEEPEST, `the deepest chain takes ${way.bytes} bytes, over ${DEEPEST}`);
assert.deepEqual(loops, [], "a function reaches itself");
