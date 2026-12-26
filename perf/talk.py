#!/usr/bin/env python3
"""What the window of a conversation and a turn of the head cost, in the console's own code.

    target/unicorn/bin/python perf/talk.py [ROOT] [OUT.json]

ROOT is a checkout where `sh blood/play/interchange.sh` has been run. Each press is counted as the
difference between two runs of the cartridge that are alike but for that press and the six updates
after it. Instructions are exact and the time is at two cycles to each: an emulator's, never the
console's. What the SDK's own type and rectangles take is not in it.
"""
import json
import struct
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HERE / "blood/turns"))
from arm import STACK, STACK_ROOM, Elf, Machine, ms  # noqa: E402

CART = 0x80000000
# After so many commands of the journey: she stands before Lophius Geode, and is off the boat.
SAVE = """
const fs = require('node:fs'), journey = JSON.parse(fs.readFileSync('tests/journey.json'));
const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('web/strata.wasm')));
w.game_init(42, 0);
for (const cmd of journey.slice(0, 18)) {
  const b = Buffer.from(JSON.stringify(cmd)), p = w.wasm_alloc(b.length);
  new Uint8Array(w.memory.buffer, p, b.length).set(b);
  if (w.game_step(p, b.length)) throw Error('refused');
  w.wasm_dealloc(p, b.length);
}
const n = w.game_save_prepare();
process.stdout.write(Buffer.from(w.memory.buffer, w.game_save_ptr(), n));
"""
STEPS = [("the window opens", ["A"], "U"), ("the next line", ["A", "U"], "A"), ("the line after", ["A", "U", "A"], "A"),
         ("a turn, to where it rests", ["A"], "R"), ("a step ahead", ["A", "R"], "U"), ("a still update", ["A"], "C0")]


def run(job):
    root, save, script = job
    out = Path(root) / "target/blood/play"
    machine = Machine(Elf((out / "arm/interchange.elf").read_bytes()), out / "arm")
    uc, sym, assets = machine.uc, machine.elf.of, out / "cartridge-assets"
    table, body, at = b"", b"", CART + 65536
    for f in sorted(p for p in assets.rglob("*") if p.is_file()):
        data = f.read_bytes()
        table += struct.pack("<32sII", str(f.relative_to(assets)).encode(), at + len(body), len(data))
        body += data + bytes(-len(data) % 16)
    uc.mem_map(CART, (65536 + len(body) + 0xFFFF) & ~0xFFFF)
    uc.mem_write(CART, table)
    uc.mem_write(at, body)
    uc.mem_write(STACK, bytes(STACK_ROOM))
    for name, data in (("ic_journey", save), ("ic_script", ",".join(script).encode())):
        uc.mem_write(sym(name + "_buf"), data)
        uc.mem_write(sym(name + "_len"), struct.pack("<I", len(data)))
    assert machine.run("ic_run") in (0, 2)
    n = struct.unpack("<I", uc.mem_read(sym("ic_words_len"), 4))[0]
    return machine.now()[0], bytes(uc.mem_read(sym("ic_words_buf"), n)).decode()


def main():
    root = Path(sys.argv[1] if len(sys.argv) > 1 else HERE).resolve()
    save = subprocess.check_output(["node", "-e", SAVE], cwd=root)
    scripts = sorted({tuple(s) for _, before, press in STEPS for s in (before, before + [press])})
    with ProcessPoolExecutor(6) as pool:
        ran = dict(zip(scripts, pool.map(run, [(str(root), save, s) for s in scripts])))
    out = {}
    for name, before, press in STEPS:
        n = ran[(*before, press)][0] - ran[tuple(before)][0]
        out[name] = dict(instructions=n, emulator_ms=ms(n), shows=ran[(*before, press)][1].split("\n")[0])
    print(json.dumps(out, indent=1, ensure_ascii=False))
    if len(sys.argv) > 2:
        Path(sys.argv[2]).write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
