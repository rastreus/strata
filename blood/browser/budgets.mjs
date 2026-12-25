// Measures the Blood WASM build and browser shell against the shared PLAYDATE.md
// budget table in perf/budgets.json.
//
// Usage:
//   node blood/browser/budgets.mjs [OUT_JSON] [--no-rebuild] [--wasm FILE]
//                                  [--blood-dir DIR] [--root DIR]
import assert from "node:assert/strict";
import { execFile, execFileSync } from "node:child_process";
import { chmodSync, cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { promisify } from "node:util";

const require = createRequire(import.meta.url);
const run = promisify(execFile);
process.env.PATH = `${process.env.HOME}/.blood/bin:${process.env.PATH}:${process.env.HOME}/.cargo/bin`; // as the shell scripts have it
const ROOT = resolve(new URL("../..", import.meta.url).pathname);

const args = process.argv.slice(2);
let outPath = null;
let noRebuild = false;
let wasmOverride = null;
let bloodDir = join(ROOT, "blood");
let siteRoot = ROOT;

for (let i = 0; i < args.length; i++) {
  const a = args[i];
  if (a === "--no-rebuild") noRebuild = true;
  else if (a === "--wasm") wasmOverride = resolve(args[++i]);
  else if (a === "--blood-dir") bloodDir = resolve(args[++i]);
  else if (a === "--root") siteRoot = resolve(args[++i]);
  else if (!a.startsWith("--") && !outPath) outPath = resolve(a);
  else throw new Error(`unknown argument: ${a}`);
}

const budgetTable = JSON.parse(readFileSync(join(ROOT, "perf/budgets.json"), "utf8"));
const B = budgetTable.budgets;
const journey = JSON.parse(readFileSync(join(ROOT, "tests/journey.json"), "utf8"));
const wasmPath = wasmOverride || join(siteRoot, "web/strata.wasm");
const probeC = join(ROOT, "blood/browser/probe.c");

function spread(values) {
  const s = [...values].sort((a, b) => a - b);
  return {
    min: s[0],
    median: s[s.length >> 1],
    p99: s[Math.floor(s.length * 0.99)],
    most: s[s.length - 1],
  };
}

function round(n, digits = 3) {
  const k = 10 ** digits;
  return Math.round(n * k) / k;
}

function findWasmLd() {
  if (process.env.BLOOD_WASM_LD) return process.env.BLOOD_WASM_LD;
  try {
    return execFileSync("sh", ["-c", "command -v wasm-ld"], { encoding: "utf8" }).trim();
  } catch {}
  const rustcV = execFileSync("rustc", ["-vV"], { encoding: "utf8" });
  const host = rustcV.split("\n").find(l => l.startsWith("host: ")).slice(6).trim();
  const sysroot = execFileSync("rustc", ["--print", "sysroot"], { encoding: "utf8" }).trim();
  return join(sysroot, `lib/rustlib/${host}/bin/gcc-ld/wasm-ld`);
}

function uleb(buf, i) {
  let v = 0, s = 0;
  while (true) {
    const c = buf[i++];
    v |= (c & 0x7f) << s;
    if ((c & 0x80) === 0) return [v >>> 0, i];
    s += 7;
  }
}

function sleb(buf, i) {
  let v = 0, s = 0;
  while (true) {
    const c = buf[i++];
    v |= (c & 0x7f) << s;
    s += 7;
    if ((c & 0x80) === 0) {
      if (s < 32 && (c & 0x40)) v |= -(1 << s);
      return [v, i];
    }
  }
}

function parseWasmStatic(bytes) {
  assert.equal(bytes[0], 0x00);
  assert.equal(bytes[1], 0x61);
  assert.equal(bytes[2], 0x73);
  assert.equal(bytes[3], 0x6d);

  let pos = 8;
  let imports = 0;
  let hasElem = false;
  let stackTop = 0x100000;
  let memoryMinPages = 0;
  let dataBytes = 0;
  let codeBytes = 0;
  let codeSec = null;

  while (pos < bytes.length) {
    const sid = bytes[pos++];
    let sz;
    [sz, pos] = uleb(bytes, pos);
    const end = pos + sz;
    if (sid === 2) {
      [imports] = uleb(bytes, pos);
    } else if (sid === 5) {
      let p = pos;
      let cnt;
      [cnt, p] = uleb(bytes, p);
      if (cnt > 0) {
        const flags = bytes[p++];
        [memoryMinPages, p] = uleb(bytes, p);
        void flags;
      }
    } else if (sid === 6) {
      let p = pos;
      let cnt;
      [cnt, p] = uleb(bytes, p);
      if (cnt > 0) {
        p += 2; // valtype, mut
        const op = bytes[p++];
        if (op === 0x41) {
          [stackTop, p] = sleb(bytes, p);
        }
      }
    } else if (sid === 9) {
      hasElem = true;
    } else if (sid === 10) {
      codeBytes = sz;
      codeSec = bytes.subarray(pos, end);
    } else if (sid === 11) {
      dataBytes = sz;
    }
    pos = end;
  }

  // Scan every function prologue for shadow-stack adjustment (handles wasm-ld's
  // 5-byte padded ULEB128 for `global.get 0`).
  assert.ok(codeSec, "missing Wasm code section");
  let [fnCount, p] = uleb(codeSec, 0);
  let maxFrame = 0;
  let maxFrameFn = -1;
  let frameFns = 0;

  for (let fi = 0; fi < fnCount; fi++) {
    let bsz;
    [bsz, p] = uleb(codeSec, p);
    const body = codeSec.subarray(p, p + bsz);
    p += bsz;
    let [lcnt, q] = uleb(body, 0);
    for (let li = 0; li < lcnt; li++) {
      [, q] = uleb(body, q);
      q += 1;
    }
    for (let k = q; k < body.length - 4; k++) {
      if (body[k] === 0x23) {
        const [g, nxt] = uleb(body, k + 1);
        if (g === 0 && nxt < body.length && body[nxt] === 0x41) {
          const [val, nxt2] = sleb(body, nxt + 1);
          if (nxt2 < body.length) {
            let frame = 0;
            if (body[nxt2] === 0x6b && val > 0) frame = val;
            else if (body[nxt2] === 0x6a && val < 0) frame = -val;
            if (frame > 0) {
              // Confirm a stack-pointer store (`global.set 0`) follows shortly after.
              let setsSp = false;
              const setEnd = Math.min(body.length - 1, nxt2 + 12);
              for (let s = nxt2 + 1; s < setEnd; s++) {
                if (body[s] === 0x24) {
                  const [sg] = uleb(body, s + 1);
                  if (sg === 0) { setsSp = true; break; }
                }
              }
              if (setsSp) {
                frameFns++;
                if (frame > maxFrame) {
                  maxFrame = frame;
                  maxFrameFn = fi;
                }
                break;
              }
            }
          }
        }
      }
    }
  }

  return {
    wasm_bytes: bytes.length,
    imports,
    has_elem: hasElem,
    stack_top: stackTop,
    memory_min_pages: memoryMinPages,
    memory_min_bytes: memoryMinPages * 65536,
    code_bytes: codeBytes,
    data_bytes: dataBytes,
    fn_count: fnCount,
    frame_fns: frameFns,
    one_stack: maxFrame,
    max_frame_fn: maxFrameFn,
  };
}

function buildProbeWasm(workDir) {
  cpSync(join(bloodDir, "browser"), join(workDir, "browser"), { recursive: true });
  cpSync(join(bloodDir, "core"), join(workDir, "core"), { recursive: true });
  writeFileSync(join(workDir, "workspace.blood"), 'Workspace { members: ["browser", "core"] }\n');
  const abiO = join(workDir, "probe.o");
  execFileSync("clang", ["--target=wasm32-unknown-unknown", "-Oz", "-c", probeC, "-o", abiO], { stdio: "pipe" });
  const linkSh = join(workDir, "probe-link.sh");
  writeFileSync(
    linkSh,
    '#!/bin/sh\nset -eu\nexec "$WEB_LD" "$@" "$WEB_ABI" --wrap=malloc --wrap=calloc --wrap=realloc --wrap=free --wrap=posix_memalign --strip-all\n'
  );
  chmodSync(linkSh, 0o755);
  const outWasm = join(workDir, "probe.wasm");
  const env = {
    ...process.env,
    WEB_LD: findWasmLd(),
    WEB_ABI: abiO,
    BLOOD_WASM_LD: linkSh,
  };
  execFileSync(
    "blood",
    ["build", "browser", "--target", "wasm32-unknown-unknown", "--release", "--opt", "z", "--emit", "cdylib", "-o", outWasm],
    { cwd: workDir, env, stdio: "pipe" }
  );
  return readFileSync(outWasm);
}

function measureShippedRuntime(wasmBytes, stackTop) {
  const PAINT_SZ = Math.min(65536, stackTop);
  const mod = new WebAssembly.Module(wasmBytes);
  const ex = new WebAssembly.Instance(mod).exports;
  const paint = () => new Uint8Array(ex.memory.buffer, stackTop - PAINT_SZ, PAINT_SZ).fill(0xa5);
  const stackDepth = () => {
    const buf = new Uint8Array(ex.memory.buffer, stackTop - PAINT_SZ, PAINT_SZ);
    for (let i = 0; i < buf.length; i++) if (buf[i] !== 0xa5) return PAINT_SZ - i;
    return 0;
  };
  const prepareInputs = () => {
    const map = new Map();
    return journey.map(cmd => {
      const s = JSON.stringify(cmd);
      if (!map.has(s)) {
        const b = Buffer.from(s);
        const p = ex.wasm_alloc(b.length);
        new Uint8Array(ex.memory.buffer, p, b.length).set(b);
        map.set(s, [p, b.length]);
      }
      return map.get(s);
    });
  };
  const inputs = prepareInputs();

  // Cold pass with shadow-stack painting
  paint();
  let t0 = performance.now();
  ex.game_init(42, 0);
  const coldStartMs = performance.now() - t0;
  const initStack = stackDepth();

  let maxStepStack = 0;
  const coldTurns = [];
  for (const [p, n] of inputs) {
    paint();
    t0 = performance.now();
    const rc = ex.game_step(p, n);
    coldTurns.push(performance.now() - t0);
    if (rc !== 0) throw new Error(`game_step failed: ${rc}`);
    const d = stackDepth();
    if (d > maxStepStack) maxStepStack = d;
  }

  paint();
  t0 = performance.now();
  const saveLen = ex.game_save_prepare();
  const coldSaveMs = performance.now() - t0;
  const saveStack = stackDepth();
  // wasm_alloc can grow memory and detach every view on the old buffer.
  const saveCopy = new Uint8Array(ex.memory.buffer, ex.game_save_ptr(), saveLen).slice();
  const sp = ex.wasm_alloc(saveCopy.length);
  new Uint8Array(ex.memory.buffer, sp, saveCopy.length).set(saveCopy);

  paint();
  t0 = performance.now();
  const loadRc = ex.game_load(sp, saveCopy.length);
  const coldLoadMs = performance.now() - t0;
  const loadStack = stackDepth();
  if (loadRc !== 0) throw new Error(`game_load failed: ${loadRc}`);
  ex.wasm_dealloc(sp, saveCopy.length);

  const memoryBytes = ex.memory.buffer.byteLength;
  const linearCoreBytes = memoryBytes - stackTop;

  // Warm steady-state pass (median of 3 runs after 1 warmup, inputs pre-copied)
  const warmStarts = [];
  const warmSaves = [];
  const warmStepMedians = [];
  const warmStepP99s = [];
  const warmStepWorst = [];
  for (let r = 0; r < 4; r++) {
    t0 = performance.now();
    for (let k = 0; k < 10; k++) ex.game_init(42, 0);
    const st = (performance.now() - t0) / 10;
    const perStep = [];
    for (const [p, n] of inputs) {
      const ts = performance.now();
      const rc = ex.game_step(p, n);
      perStep.push(performance.now() - ts);
      if (rc !== 0) throw new Error(`warm game_step failed: ${rc}`);
    }
    t0 = performance.now();
    for (let k = 0; k < 10; k++) ex.game_save_prepare();
    const sv = (performance.now() - t0) / 10;
    if (r >= 1) {
      warmStarts.push(st);
      warmSaves.push(sv);
      const sp2 = spread(perStep);
      warmStepMedians.push(sp2.median);
      warmStepP99s.push(sp2.p99);
      warmStepWorst.push(sp2.most);
    }
  }

  const coldSpread = spread(coldTurns);
  return {
    start_ms: round(spread(warmStarts).median, 4),
    start_cold_ms: round(coldStartMs, 4),
    save_ms: round(spread(warmSaves).median, 4),
    save_cold_ms: round(coldSaveMs, 4),
    load_cold_ms: round(coldLoadMs, 4),
    turn_ms: {
      median: round(spread(warmStepMedians).median, 4),
      p99: round(spread(warmStepP99s).median, 4),
      most: round(spread(warmStepWorst).median, 4),
      cold_most: round(coldSpread.most, 4),
    },
    stack: {
      init: initStack,
      step_max: maxStepStack,
      save: saveStack,
      load: loadStack,
      deepest: Math.max(initStack, maxStepStack, saveStack, loadStack),
    },
    memory_bytes: memoryBytes,
    core_linear_bytes: linearCoreBytes,
    save_bytes: saveLen,
    commands: journey.length,
  };
}

// The 36 runs of the matrices, as strata-cli plays them. One journey says nothing of a later game
// that is longer, which is how phase 27's writer came to double itself unseen.
async function matrixRuns(workDir) {
  execFileSync("cargo", ["build", "--locked", "--release", "-q", "-p", "strata-cli"], { cwd: ROOT, stdio: "pipe" });
  const jobs = [];
  for (const seed of [42, 7, 1234]) for (const profile of ["befriend", "fight", "opportunist", "quiet", "idler", "random"]) {
    for (const heed of [[], ["--heed"]]) jobs.push({ seed, name: [profile, seed, ...heed].join(" "), args: ["--run", profile, "--seed", String(seed), ...heed] });
  }
  return Promise.all(jobs.map(async ({ seed, name, args }, i) => {
    const file = join(workDir, `run-${i}.json`);
    await run(join(ROOT, "target/release/strata-cli"), [...args, "--trace", file], { maxBuffer: 1 << 26 });
    return { seed, name, trace: JSON.parse(readFileSync(file, "utf8")) };
  }));
}

function measureWrappedHeap(probe, { seed, trace }) {
  const ex = new WebAssembly.Instance(probe).exports;
  // Where the game is comes first in the view, and reading all of it 160,000 times takes minutes.
  const where = () => {
    const head = Buffer.from(ex.memory.buffer, ex.game_view_ptr(), Math.min(ex.game_view_len(), 256)).toString();
    const [, mode, map] = /^\{"mode":"(\w+)","turn":\d+,"seed":\d+,"map":\{"id":"(\w+)"/.exec(head);
    return { mode, map };
  };
  ex.game_init(seed, 0);
  const initLive = ex.heap_live();
  const initPeak = ex.heap_peak();
  let maxLive = initLive;
  let longestView = 0;

  const roadAsks = [];
  const roadBytes = [];
  let anyStepMaxAsks = 0;
  let anyStepMaxBytes = 0;

  let was = where();
  for (const cmd of trace) {
    const raw = Buffer.from(JSON.stringify(cmd));
    const p = ex.wasm_alloc(raw.length);
    new Uint8Array(ex.memory.buffer, p, raw.length).set(raw);
    ex.heap_reset_step();
    const rc = ex.game_step(p, raw.length);
    if (rc !== 0) throw new Error(`probe game_step failed: ${rc}`);
    const a = ex.heap_asks();
    const b = ex.heap_bytes();
    maxLive = Math.max(maxLive, ex.heap_live());
    longestView = Math.max(longestView, ex.game_view_len());
    ex.wasm_dealloc(p, raw.length);
    const now = where();
    if (cmd && typeof cmd === "object" && "Move" in cmd) {
      anyStepMaxAsks = Math.max(anyStepMaxAsks, a);
      anyStepMaxBytes = Math.max(anyStepMaxBytes, b);
      if (was.mode === "overworld" && now.mode === "overworld" && was.map === now.map) {
        roadAsks.push(a);
        roadBytes.push(b);
      }
    }
    was = now;
  }
  const peak = ex.heap_peak();
  ex.game_save_prepare();
  return {
    init_live: initLive,
    init_peak: initPeak,
    journey_live_max: maxLive,
    // The browser saves as it goes, and keeps that text too. No budget counts it, here or on the console.
    live_with_a_save: ex.heap_live(),
    longest_view: longestView,
    core_heap_peak: peak,
    road_steps: roadAsks.length,
    step_asks: spread(roadAsks),
    step_bytes: spread(roadBytes),
    any_move_max_asks: anyStepMaxAsks,
    any_move_max_bytes: anyStepMaxBytes,
    probe_memory_bytes: ex.memory.buffer.byteLength,
  };
}

function measureHeap(probeBytes, runs) {
  const probe = new WebAssembly.Module(probeBytes);
  const recorded = measureWrappedHeap(probe, { seed: 42, trace: journey });
  const every = runs.map(r => ({ name: r.name, ...measureWrappedHeap(probe, r) }));
  const most = pick => every.reduce((top, r) => (pick(r) > top.is ? { is: pick(r), in: r.name } : top), { is: 0, in: "" });
  return {
    ...recorded,
    runs: {
      games: every.length,
      road_steps: every.reduce((n, r) => n + r.road_steps, 0),
      journey_live_max: most(r => r.journey_live_max),
      live_with_a_save: most(r => r.live_with_a_save),
      longest_view: most(r => r.longest_view),
      core_heap_peak: most(r => r.core_heap_peak),
      step_asks: most(r => r.step_asks.most),
      step_bytes: most(r => r.step_bytes.most),
    },
  };
}

function measurePictureMemory(wasmBytes) {
  const loadMod = (file, need) => {
    const src = readFileSync(join(siteRoot, file), "utf8");
    const m = { exports: {} };
    new Function("module", "require", src)(m, () => need);
    return m.exports;
  };
  const Lens = loadMod("web/strata-lens.js");
  const Country = loadMod("web/strata-country.js", Lens);
  const ex = new WebAssembly.Instance(new WebAssembly.Module(wasmBytes)).exports;
  const told = k => Buffer.from(ex.memory.buffer, ex[`game_${k}_ptr`](), ex[`game_${k}_len`]()).toString();
  ex.game_init(42, 0);
  const maps = new Map();
  for (const cmd of journey) {
    const raw = Buffer.from(JSON.stringify(cmd));
    const p = ex.wasm_alloc(raw.length);
    new Uint8Array(ex.memory.buffer, p, raw.length).set(raw);
    if (ex.game_step(p, raw.length) !== 0) throw new Error("picture survey step failed");
    ex.wasm_dealloc(p, raw.length);
    const v = JSON.parse(told("view"));
    if (v.mode === "overworld" && !maps.has(v.map.id)) maps.set(v.map.id, v);
  }
  // The backing stores retained, with every row offset. What the art cutters are given is not kept.
  const retainedBytes = obj => Object.values(obj).reduce((sum, field) => sum + (ArrayBuffer.isView(field) ? field.buffer.byteLength : 0), 0);
  // As in phase 26, a person is charged all 48 views at full size. One is drawn first, in case that keeps more.
  const sample = Country.cutOut(new Uint8Array(128 * 128 * 4), 128);
  const survey = v => {
    const w = Country.survey(v.map, v.abilities), eye = Lens.eyeAt(v.player_x, v.player_y, 0);
    Country.look({ map: v.map, abilities: v.abilities, eye, time: 1.7, extras: [], busy: new Set(), barred: [] });
    Country.figure(eye, sample, eye.x + eye.fx * 2, eye.y + eye.fy * 2, 0, [0, 0],
      new Uint32Array(4 * Lens.WIDE * Lens.HIGH), 2 * Lens.WIDE, { ink: 1, paper: 2 });
    const used = new Set();
    for (const list of w.stands) if (list) for (const s of list) if (s.name) used.add(s.name);
    for (const name of used) for (let side = 0; side < 16; side++) Country.cutOf(name, side);
    const { cuts, skins, plots } = Country.held();
    const sum = levels => levels.flat().reduce((n, level) => n + (ArrayBuffer.isView(level) ? level.byteLength : retainedBytes(level)), 0);
    const npcs = new Set(v.map.entities.filter(e => e.kind === "npc" && e.svg_file).map(e => e.svg_file));
    const one = {
      map: v.map.id, models: used.size, cuts: cuts.length,
      cut_bytes: sum(cuts), skin_bytes: sum(Object.values(skins)), plot_bytes: sum(Object.values(plots)), npcs: npcs.size,
      view_bytes_128: retainedBytes(sample), views_bytes_all48: npcs.size * 48 * retainedBytes(sample),
    };
    one.total_bytes = one.cut_bytes + one.skin_bytes + one.plot_bytes + one.views_bytes_all48;
    assert.ok(one.view_bytes_128 > 0 && one.cut_bytes > 0);
    return one;
  };
  const grown = survey(maps.get("grown"));
  assert.equal(grown.cuts, grown.models * 16, "the full grown survey must fit at once");
  // Then every country one after another, looked at from every side: what a long game could come to keep.
  assert.equal(maps.size, 12);
  const crossed = [...maps.values()].map(survey).reduce((a, b) => (b.total_bytes > a.total_bytes ? b : a));
  return { ...grown, crossed };
}

async function measureFrameMs() {
  const { launch, missing } = require(join(ROOT, "tests/chrome.js"));
  if (missing) throw new Error(missing);
  const chrome = await launch({ root: siteRoot });
  try {
    const page = await chrome.open("./", { width: 1280, height: 800, still: true });
    await page.until("window.StrataGame");
    const res = await page.run(async trace => {
      const wasm = await StrataWasm.load("web/strata.wasm");
      wasm.init(42);
      const poses = [];
      let lastMap = "";
      for (let i = 0; i < trace.length; i++) {
        const { view } = wasm.step(trace[i]);
        if (view.mode === "overworld" && (view.map.id !== lastMap || i % 60 === 0)) {
          poses.push({ map: view.map.id, save: wasm.save() });
          lastMap = view.map.id;
        }
      }
      const canvas = document.querySelector("#strata-canvas");
      const ctx = canvas.getContext("2d");
      const times = [];
      const seenMaps = new Set();
      for (const p of poses.slice(0, 71)) {
        const view = StrataGame.load(p.save);
        seenMaps.add(view.map.id);
        // Flush once after map load, then time moving turn frames (ArrowRight + ArrowLeft)
        ctx.getImageData(0, 0, 1, 1);
        for (const key of ["ArrowRight", "ArrowLeft"]) {
          const t0 = performance.now();
          document.body.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
          ctx.getImageData(0, 0, 1, 1);
          times.push(performance.now() - t0);
        }
      }
      times.sort((a, b) => a - b);
      return {
        poses: poses.slice(0, 71).length,
        frames: times.length,
        maps: seenMaps.size,
        min: +times[0].toFixed(3),
        median: +times[times.length >> 1].toFixed(3),
        p99: +times[Math.floor(times.length * 0.99)].toFixed(3),
        most: +times[times.length - 1].toFixed(3),
        over_20ms: times.filter(t => t > 20).length,
      };
    }, journey);
    return res;
  } finally {
    await chrome.close();
  }
}

async function main() {
  const shippedBytes = readFileSync(wasmPath);
  let rebuiltMatches = null;
  if (!noRebuild && !wasmOverride) {
    const tmp = mkdtempSync(join(tmpdir(), "strata-wasm-repro-"));
    try {
      execFileSync("sh", [join(ROOT, "blood/browser/build.sh"), tmp], { stdio: "pipe" });
      const fresh = readFileSync(join(tmp, "strata.wasm"));
      rebuiltMatches = fresh.equals(shippedBytes);
      assert.ok(rebuiltMatches, "web/strata.wasm does not match fresh blood/browser/build.sh output");
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  }

  const stat = parseWasmStatic(shippedBytes);
  assert.equal(stat.imports, 0, "expected zero Wasm imports");
  assert.equal(stat.has_elem, false, "expected zero elem section");

  const rt = measureShippedRuntime(shippedBytes, stat.stack_top);

  const probeDir = mkdtempSync(join(tmpdir(), "strata-wasm-probe-"));
  let heap;
  try {
    heap = measureHeap(buildProbeWasm(probeDir), await matrixRuns(probeDir));
  } finally {
    rmSync(probeDir, { recursive: true, force: true });
  }

  const pictures = measurePictureMemory(shippedBytes);
  const frame = await measureFrameMs();

  const coreMeasured = Math.max(heap.core_heap_peak, heap.runs.core_heap_peak.is, rt.core_linear_bytes);
  // The recorded journey is where phase 26 measured. The law is held to the most of any game.
  const worst = {
    journey: Math.max(heap.journey_live_max, heap.runs.journey_live_max.is),
    asks: Math.max(heap.step_asks.most, heap.runs.step_asks.is),
    bytes: Math.max(heap.step_bytes.most, heap.runs.step_bytes.is),
    pictures: Math.max(pictures.total_bytes, pictures.crossed.total_bytes),
  };
  const verdicts = [
    { key: "frame_ms", what: "The country, in a moving frame", is: frame.most, budget: B.frame_ms, unit: "ms", met: frame.most <= B.frame_ms },
    { key: "turn_ms", what: "A turn (steady-state worst of 4,315)", is: rt.turn_ms.most, budget: B.turn_ms, unit: "ms", met: rt.turn_ms.most <= B.turn_ms },
    { key: "stack", what: "Stack, the core at its deepest", is: rt.stack.deepest, budget: B.stack, unit: "B", met: rt.stack.deepest <= B.stack },
    { key: "one_stack", what: "Stack, any one function", is: stat.one_stack, budget: B.one_stack, unit: "B", met: stat.one_stack <= B.one_stack },
    { key: "journey", what: "Heap, a journey (max live)", is: worst.journey, budget: B.journey, unit: "B", met: worst.journey <= B.journey },
    { key: "core", what: "Heap, core with world and graph", is: coreMeasured, budget: B.core, unit: "B", met: coreMeasured <= B.core },
    { key: "pictures", what: "Heap, pictures kept to hand", is: worst.pictures, budget: B.pictures, unit: "B", met: worst.pictures <= B.pictures },
    { key: "step_asks", what: "A step along a road, allocations", is: worst.asks, budget: B.step_asks, unit: "", met: worst.asks <= B.step_asks },
    { key: "step_bytes", what: "A step along a road, bytes", is: worst.bytes, budget: B.step_bytes, unit: "B", met: worst.bytes <= B.step_bytes },
    { key: "save_ms", what: "Saving", is: rt.save_ms, budget: B.save_ms, unit: "ms", met: rt.save_ms <= B.save_ms },
    { key: "start_ms", what: "Starting", is: rt.start_ms, budget: B.start_ms, unit: "ms", met: rt.start_ms <= B.start_ms },
  ];

  const report = {
    platform: "blood-wasm",
    node: process.version,
    wasm_path: wasmPath,
    rebuilt_matches: rebuiltMatches,
    static: stat,
    runtime: rt,
    heap,
    pictures,
    frame,
    verdicts,
  };
  const json = JSON.stringify(report, null, 2) + "\n";
  if (outPath) writeFileSync(outPath, json);
  process.stdout.write(json);
  process.exit(0);
}

main().catch(err => {
  console.error(err);
  process.exit(1);
});
