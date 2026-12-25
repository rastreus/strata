// Holds the Blood core to the frozen Rust, case by case. Reads one part of the oracle's corpus
// from a pipe: node gate.mjs GATE.wasm < part, or SHELL.wasm for the
// parts that are looked at. `sh gate.sh` runs them all.
import assert from "node:assert/strict";
import { readFileSync, readSync } from "node:fs";

const wasm = readFileSync(process.argv[2]);
// Blood hands these over as it plays a script, and is told at once if Rust had something else.
let desk;
const { exports: blood } = (await WebAssembly.instantiate(wasm, {
  env: { desk_at: () => {}, desk_give: (what, at, n) => desk(what, Buffer.from(blood.memory.buffer, at, n)) },
})).instance;
blood.__wasm_call_ctors?.();
const ROOM = 1 << 20;
const room = bytes => {
  const at = blood.blood_alloc(bytes, 16) >>> 0;
  assert.ok(at, "out of memory");
  return at;
};
const input = room(ROOM);
const output = room(ROOM);
// Memory grows under a view, which then reads as empty.
const heap = () => new Uint8Array(blood.memory.buffer);

let pool = Buffer.alloc(1 << 22);
let from = 0;
let to = 0;
/** The next `n` bytes of the corpus. They last until the next call. */
function next(n) {
  if (to - from < n) {
    const kept = to - from;
    const wide = n > pool.length ? Buffer.alloc(n * 2) : pool;
    pool.copy(wide, 0, from, to);
    [pool, from, to] = [wide, 0, kept];
    while (to < n) {
      let got = 0;
      try {
        got = readSync(0, pool, to, pool.length - to);
      } catch (e) {
        if (e.code !== "EAGAIN") throw e;
        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 1);
        continue;
      }
      assert.ok(got, "the corpus stops short");
      to += got;
    }
  }
  return pool.subarray(from, from += n);
}
const u32 = () => next(4).readUInt32LE();
const run = () => next(u32());

const SAME = 0xffffffff;
const [SAVE, NEW, DICE, MOVES, CAST, WORDS, END] = [0, 1, 2, 3, 4, 5, 6];
const [GRAPH, DECISIONS, MAP, MAPS, DEAL, TIES, SIGHT, ACT, PLAY, WATCH] = [7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
const asks = {
  [SAVE]: [["copy", (n) => blood.gate_copy(input, n, output, ROOM)], ["open", (n) => blood.gate_open(input, n, output, ROOM)]],
  [NEW]: [["new", (n, seed) => blood.gate_new(seed, output, ROOM)]],
  [DICE]: [["dice", (n, seed) => (blood.gate_dice(seed, output, 2048), 2048 * 8)]],
  [MOVES]: [["moves", (n, seed) => blood.gate_moves(seed, input, n, output, ROOM)]],
  [CAST]: [["cast", () => blood.gate_cast(output, ROOM)]],
  [WORDS]: [["words", () => blood.gate_words(output, ROOM)]],
  [GRAPH]: [["read", n => blood.gate_graph(input, n, output, ROOM)]],
  [DECISIONS]: [["table", () => blood.gate_decisions(output, ROOM)]],
  [MAP]: [["read", n => blood.gate_map(input, n, output, ROOM)]],
  [MAPS]: [["table", () => blood.gate_maps(output, ROOM)]],
  [DEAL]: [["deal", (n, seed) => blood.gate_deal(seed, output, ROOM)]],
  [TIES]: [["ties", n => blood.gate_ties(input, n, output, ROOM)]],
  [SIGHT]: [["sight", n => blood.gate_sight(input, n, output, ROOM)]],
  [PLAY]: [["play", n => blood.gate_play(input, n, output, ROOM)]],
  [ACT]: [["act", n => blood.gate_act(input, n, output, ROOM)]],
};
// Reading the files is work for the desk. Everything else is what a console would do.
const PARSED = [GRAPH, DECISIONS, MAP, MAPS];
// The console's 8 MiB hold the core's tables and everything it ever takes: PLAYDATE.md's budget.
const HEAP = 2 << 20;
// The buffers here, and the shadow stack that comes with every wasm.
const NOT_THE_CORE = 2 * ROOM + (1 << 20);
const JSON_ERROR = "invalid save json: ";

// `tests/answers.rs` and `tests/doorstep.rs` have these: what the first act may not say.
const WITHHELD = {
  "the shore keeps its answers": [
    "mola", "the sleeper", "too deeply", "sleeps too hard", "out of tune", "deep asleep", "wake her", "waking chord", "quiet rim",
  ],
  "the crossing keeps its secrets": ["collection", "mola", "chime", "sleep", "wake", "ending", "rim", "roundel"],
};
/** Every line, name and answer Blood shows in a case. */
const shown = said => said.toString().split("\n").filter((l, i) => l && i % 2).map(l => JSON.parse(l).dialogue).filter(Boolean)
  .flatMap(d => [d.speaker, ...d.lines, ...d.choices.map(c => c.label)]);
let kept = 0;

// What a shell is shown: shell/shell.blood has these numbers, and oracle/src/watch.rs.
const [TOLD, NEWS, PAGE, WRITTEN, FRESH, GROUND, SAVED, REFUSED, DONE] = [0, 1, 2, 3, 4, 5, 6, 7, 255];
const HANDED = ["told", "new", "page", "written", "fresh", "ground", "saved", "refused"];
const handed = {};
/** Plays a script through Blood's seam, and holds all that it hands over to Rust's. */
function watch(label, raw) {
  const lines = raw.toString().split("\n");
  let fresh, page, first;
  let looks = 0, more = 0, turns = 0;
  const expect = what => {
    const is = next(1)[0];
    const said = run();
    assert.equal(is, what, `${label}: after ${turns} commands Rust has ${HANDED[is] ?? "nothing"} and Blood ${HANDED[what] ?? "nothing"}`);
    return said;
  };
  const kept = what => {
    const said = expect(what);
    return said.length ? Buffer.from(said) : fresh;
  };
  desk = (what, got) => {
    handed[HANDED[what]] = (handed[HANDED[what]] ?? 0) + 1;
    if (what === TOLD) turns++;
    if (what === NEWS) {
      // A count may say that something moved when it came back to where it was. It may never
      // miss anything, which would show below as well.
      const said = expect(NEWS);
      for (let i = 0; i < 10; i++) {
        assert.ok(got[i] >= said[i] && got[i] <= 49, `${label}: part ${i} is new after ${turns} commands, and Blood does not say so`);
        more += got[i] - said[i];
      }
      fresh = Buffer.from(expect(FRESH));
      page = kept(PAGE);
      looks++;
      return;
    }
    const said = what === PAGE ? page : what === FRESH ? fresh : what === WRITTEN ? kept(WRITTEN) : expect(what);
    // A save that is not JSON is refused by both, each in its own words.
    if (what === REFUSED && said.subarray(0, JSON_ERROR.length).equals(got.subarray(0, JSON_ERROR.length))) return;
    if (got.equals(said) || first) return;
    let at = 0;
    while (at < got.length && got[at] === said[at]) at++;
    const near = b => b.subarray(Math.max(0, at - 90), at + 90).toString();
    first = `${label}, ${HANDED[what]} after ${turns} commands:\n  Blood ${near(got)}\n  Rust  ${near(said)}`;
  };
  const at = room(raw.length);
  heap().set(raw, at);
  blood.shell_play(at, raw.length);
  blood.blood_free?.(at, raw.length, 16);
  expect(DONE);
  if (first) {
    console.error(first);
    wrong.push(label);
  }
  seen.scripts++;
  seen.lines += lines.length;
  seen.commands += turns;
  seen.looks += looks;
  seen.over_said += more;
}
const seen = { scripts: 0, lines: 0, commands: 0, looks: 0, over_said: 0 };

const tally = {};
const verdicts = {};
const wrong = [];
let settled = 0;
let marks = 0;
let held = 0;
let cases = 0;
let told;
for (;;) {
  const label = run().toString();
  const kind = next(1)[0];
  const seed = next(8).readBigUInt64LE();
  const raw = Buffer.from(run());
  const answers = next(1)[0];
  if (kind === END) {
    told = JSON.parse(raw);
    break;
  }
  tally[label] = (tally[label] ?? 0) + 1;
  cases++;
  if (kind === WATCH) {
    watch(label, raw);
    continue;
  }
  assert.equal(answers, asks[kind].length);
  assert.ok(raw.length <= ROOM);
  heap().set(raw, input);
  for (const [name, ask] of asks[kind]) {
    const ok = next(1)[0] === 1;
    const length = u32();
    const want = length === SAME ? raw : next(length);
    let got, did, trap;
    try {
      const n = ask(raw.length, seed);
      did = n >= 0;
      got = Buffer.from(blood.memory.buffer, output, did ? n : -n - 1);
    } catch (e) {
      trap = String(e);
    }
    let same = !trap && did === ok;
    if (same && ok) same = got.equals(want);
    if (same && WITHHELD[label]) {
      for (const l of shown(got)) {
        kept++;
        for (const secret of WITHHELD[label]) assert.ok(!l.toLowerCase().includes(secret), `${label}: ${l}`);
      }
    }
    if (same && kind === NEW && seed < 200n) marks += JSON.parse(got).run.marks.length;
    // One of the parser's, or one of the maps', or an act's.
    if (same && !ok && (kind === GRAPH || kind === MAP)) same = got.equals(want);
    if ((kind === GRAPH || kind === MAP) && same) verdicts[ok ? "read" : "refused"] = (verdicts[ok ? "read" : "refused"] ?? 0) + 1;
    // A save that is not JSON is refused by both, each in its own words. Every other refusal is
    // the game's, and has to be said the same.
    if (same && !ok && name === "open") {
      const [a, b] = [got.toString(), want.toString()];
      same = b.startsWith(JSON_ERROR) ? a.startsWith(JSON_ERROR) : a === b;
      const why = b.startsWith(JSON_ERROR) ? "invalid save json" : b.replace(/\d+$/, "N");
      verdicts[why] = (verdicts[why] ?? 0) + 1;
    } else if (same && name === "open") {
      verdicts.opened = (verdicts.opened ?? 0) + 1;
    }
    if (!same && wrong.push(label) <= 5) {
      const g = trap ?? got.toString();
      const w = want.toString();
      let at = 0;
      while (at < g.length && g[at] === w[at]) at++;
      const near = s => s.slice(Math.max(0, at - 60), at + 60);
      if (kind === PLAY) {
        const step = g.slice(0, at).split("\n").length - 1 >> 1;
        console.error(`after ${raw.toString().split("\0")[0].split("\n").slice(0, step + 1).join(" ")}`);
      }
      console.error(`${label}, ${name}: Blood ${did ? "took" : "refused"}, Rust ${ok ? "took" : "refused"}\n  Blood ${near(g)}\n  Rust  ${near(w)}\n  of ${raw.toString().slice(0, 300)}`);
    }
    if (trap) throw new Error(`a trap: ${trap}`);
  }
  if (!PARSED.includes(kind)) held = blood.memory.buffer.byteLength - NOT_THE_CORE;
  // Everything a case takes it gives back, so the heap stops growing.
  if (cases === 500) settled = blood.memory.buffer.byteLength;
}
assert.equal(wrong.length, 0, `${wrong.length} answers differ`);
assert.deepEqual(tally, told.of, "every case that was sent came");
assert.equal(seen.looks, told.looks, "every look was taken");
assert.ok(held <= HEAP, `the core holds ${held} bytes, over ${HEAP}`);
if (marks) assert.equal(marks, 8787, "the marks of seeds 0 to 199");
const grown = settled ? blood.memory.buffer.byteLength - settled : 0;
console.log(JSON.stringify({ cases, of: tally, opened: verdicts, marks, tied: told.tied, rust_fell: told.fell, play: told.play, kept, seen: { ...seen, rust_stale: told.stale, ...handed }, heap: held, grown }));
