// Node side of the cross-shell comparisons. Keep the Wasm bytes independent
// of the page loader and of each shell's own command and restart schedules.
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');

module.exports = function wasmHost() {
  const module = new WebAssembly.Module(readFileSync(require.resolve('../web/strata.wasm')));
  const w = new WebAssembly.Instance(module).exports;

  function send(fn, bytes) {
    const p = w.wasm_alloc(bytes.length);
    try {
      new Uint8Array(w.memory.buffer, p, bytes.length).set(bytes);
      return fn(p, bytes.length);
    } finally {
      w.wasm_dealloc(p, bytes.length);
    }
  }

  function command(cmd) {
    const text = JSON.stringify(cmd);
    assert.equal(send(w.game_step, Buffer.from(text)), 0, text);
  }

  function view() {
    return JSON.parse(Buffer.from(w.memory.buffer, w.game_view_ptr(), w.game_view_len()));
  }

  function save() {
    // The next save reuses this memory. Keep an owned copy, including all 64 seed bits.
    const n = w.game_save_prepare();
    return Buffer.from(new Uint8Array(w.memory.buffer, w.game_save_ptr(), n));
  }

  w.game_init(42, 0);
  return {
    init: w.game_init, command, view, save,
    step(cmd) { command(cmd); return view(); },
    load(raw) { return send(w.game_load, Buffer.from(raw)); }
  };
};
