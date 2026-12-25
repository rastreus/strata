#!/usr/bin/env python3
"""Proves live save interchange on the Cortex-M7 Arm build of StrataPlay
(blood/cartridge/build/arm/*.ll.o) inside Unicorn with Playdate OS 3.1.2
non-overwriting rename semantics (disk.over = false).

    arm_interchange.py ELF ASSETS [--corrupt]
"""
import json
import struct
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "blood/turns"))
from arm import STACK, STACK_ROOM, Elf, Machine  # noqa: E402

CART = 0x80000000


def wasm_checkpoints():
    script = r"""
const fs = require('node:fs');
const journey = JSON.parse(fs.readFileSync('tests/journey.json', 'utf8'));
const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('web/strata.wasm')));
const save = () => { const n = w.game_save_prepare(); return Buffer.from(w.memory.buffer, w.game_save_ptr(), n).toString(); };
const step = cmd => {
  const b = Buffer.from(JSON.stringify(cmd)), p = w.wasm_alloc(b.length);
  new Uint8Array(w.memory.buffer, p, b.length).set(b);
  if (w.game_step(p, b.length) !== 0) throw Error('step fail');
  w.wasm_dealloc(p, b.length);
};
const out = {};
w.game_init(42, 0);
for (let i = 0; i < journey.length; i++) {
  step(journey[i]);
  if (i + 1 === 35) out.act1 = save();
  if (i + 1 === 711) out.act2 = save();
  if (i + 1 === 4062) out.act3 = save();
  if (i + 1 === 4315) {
    out.ending = save();
    step('ContinueAfterVictory');
    out.post_ending = save();
  }
}
console.log(JSON.stringify(out));
"""
    raw = subprocess.check_output(["node", "-e", script], cwd=ROOT, text=True)
    return json.loads(raw)


def run_case(elf_bytes: bytes, assets: Path, save_in: bytes, script: str):
    machine = Machine(Elf(elf_bytes), Path(sys.argv[1]).parent)
    uc = machine.uc
    files = [f for f in sorted(assets.rglob("*")) if f.is_file()]
    table, body, at = b"", b"", CART + 65536
    for f in files:
        data = f.read_bytes()
        table += struct.pack("<32sII", str(f.relative_to(assets)).encode(), at + len(body), len(data))
        body += data + bytes(-len(data) % 16)
    uc.mem_map(CART, (65536 + len(body) + 0xFFFF) & ~0xFFFF)
    uc.mem_write(CART, table)
    uc.mem_write(at, body)
    uc.mem_write(STACK, b"\xa5" * STACK_ROOM)

    sym = machine.elf.of
    uc.mem_write(sym("ic_journey_buf"), save_in)
    uc.mem_write(sym("ic_journey_len"), struct.pack("<I", len(save_in)))
    sb = script.encode()
    uc.mem_write(sym("ic_script_buf"), sb)
    uc.mem_write(sym("ic_script_len"), struct.pack("<I", len(sb)))

    rc = machine.run("ic_run")
    assert rc == 0, f"ic_run returned {rc}"
    stack = bytes(uc.mem_read(STACK, STACK_ROOM))
    deepest = STACK_ROOM - next(i for i, b in enumerate(stack) if b != 0xA5)
    out_len = struct.unpack("<I", uc.mem_read(sym("ic_journey_len"), 4))[0]
    out_bytes = bytes(uc.mem_read(sym("ic_journey_buf"), out_len))
    words_len = struct.unpack("<I", uc.mem_read(sym("ic_words_len"), 4))[0]
    words = bytes(uc.mem_read(sym("ic_words_buf"), words_len)).decode("utf-8", errors="replace")
    return out_bytes, words, deepest


def main():
    elf_path = Path(sys.argv[1])
    assets = Path(sys.argv[2])
    corrupt = "--corrupt" in sys.argv[3:]
    elf_bytes = elf_path.read_bytes()
    cp = wasm_checkpoints()

    cases = [
        ("act1_doorstep", cp["act1"].encode(), "A,C17,C-17,SETTLE,B,C46,B,SAVE", cp["act1"].encode(), None),
        ("act2_grown", cp["act2"].encode(), "A,C17,C-17,SETTLE,B,C46,B,SAVE", cp["act2"].encode(), None),
        ("act3_quiet_rim", cp["act3"].encode(), "A,C17,C-17,SETTLE,B,C46,B,SAVE", cp["act3"].encode(), None),
        ("ending_chord", cp["ending"].encode(), "A,SAVE", cp["ending"].encode(), "The Chord Held"),
        ("ending_continue", cp["ending"].encode(), "A,ADVANCE_ENDING,SAVE", cp["post_ending"].encode(), None),
    ]

    results = []
    max_stack = 0
    for name, save_in, script, expect, want_word in cases:
        got, words, deepest = run_case(elf_bytes, assets, save_in, script)
        if corrupt and name == "act2_grown":
            b = bytearray(got)
            b[len(b) // 2] ^= 1
            got = bytes(b)
        max_stack = max(max_stack, deepest)
        if got != expect:
            sys.exit(f"FAIL [{name}]: Cortex-M7 journey.json differs from Wasm save ({len(got)} vs {len(expect)} B)")
        if want_word and want_word not in words:
            sys.exit(f"FAIL [{name}]: missing {want_word!r} on Playdate screen")
        if deepest > 10000:
            sys.exit(f"FAIL [{name}]: stack depth {deepest} B exceeds 10,000 B console limit")
        results.append({"case": name, "bytes": len(got), "stack": deepest, "exact": True})

    print(json.dumps({"arm_interchange": "byte-identical", "cases": results, "max_stack": max_stack}))


if __name__ == "__main__":
    main()
