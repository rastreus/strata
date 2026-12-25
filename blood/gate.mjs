// Holds the Blood core to the frozen Rust, case by case. Reads one part of the oracle's corpus
// from a pipe: node gate.mjs GATE.wasm < part. `sh gate.sh` runs all four.
import assert from "node:assert/strict";
import { readFileSync, readSync } from "node:fs";

const wasm = readFileSync(process.argv[2]);
const { exports: blood } = (await WebAssembly.instantiate(wasm)).instance;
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
const asks = {
  [SAVE]: [["copy", (n) => blood.gate_copy(input, n, output, ROOM)], ["open", (n) => blood.gate_open(input, n, output, ROOM)]],
  [NEW]: [["new", (n, seed) => blood.gate_new(seed, output, ROOM)]],
  [DICE]: [["dice", (n, seed) => (blood.gate_dice(seed, output, 2048), 2048 * 8)]],
  [MOVES]: [["moves", (n, seed) => blood.gate_moves(seed, input, n, output, ROOM)]],
  [CAST]: [["cast", () => blood.gate_cast(output, ROOM)]],
  [WORDS]: [["words", () => blood.gate_words(output, ROOM)]],
};
const JSON_ERROR = "invalid save json: ";

const tally = {};
const verdicts = {};
const wrong = [];
let settled = 0;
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
      console.error(`${label}, ${name}: Blood ${did ? "took" : "refused"}, Rust ${ok ? "took" : "refused"}\n  Blood ${near(g)}\n  Rust  ${near(w)}\n  of ${raw.toString().slice(0, 300)}`);
    }
    if (trap) throw new Error(`a trap: ${trap}`);
  }
  // Everything a case takes it gives back, so the heap stops growing.
  if (cases === 500) settled = blood.memory.buffer.byteLength;
}
assert.equal(wrong.length, 0, `${wrong.length} answers differ`);
assert.deepEqual(tally, told.of, "every case that was sent came");
const grown = settled ? blood.memory.buffer.byteLength - settled : 0;
console.log(JSON.stringify({ cases, of: tally, opened: verdicts, rust_fell: told.fell, heap: blood.memory.buffer.byteLength, grown }));
