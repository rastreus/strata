"""Plays the rehearsal's Arm build to its end in the emulator: arm.py ELF ASSETS LOG

It says how deep the stack went, which on the console is about 10,000 bytes, and what was run. The
country is drawn as on the console, and the words only measured. What the console's own library would
do is not in the counts.
"""
import struct
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "turns"))
from arm import STACK, STACK_ROOM, Elf, Machine, ms  # noqa: E402

CART = 0x80000000


def main(elf, assets, log):
    machine = Machine(Elf(Path(elf).read_bytes()), Path(elf).parent)
    uc = machine.uc
    files = [f for f in sorted(Path(assets).rglob("*")) if f.is_file()]
    table, body, at = b"", b"", CART + 65536
    for f in files:
        data = f.read_bytes()
        table += struct.pack("<32sII", str(f.relative_to(assets)).encode(), at + len(body), len(data))
        body += data + bytes(-len(data) % 16)
    uc.mem_map(CART, (65536 + len(body) + 0xFFFF) & ~0xFFFF)
    uc.mem_write(CART, table)
    uc.mem_write(at, body)
    uc.mem_write(STACK, b"\xa5" * STACK_ROOM)
    begun = time.monotonic()
    size = machine.run("arm_start")
    updates, more = 0, 1
    while more:
        more = machine.run("arm_play", 200)
        updates += 200
        if updates > 20000:
            sys.exit("the rehearsal does not end")
    stack = bytes(uc.mem_read(STACK, STACK_ROOM))
    deepest = STACK_ROOM - next(i for i, b in enumerate(stack) if b != 0xA5)
    word = lambda name: struct.unpack("<I", uc.mem_read(machine.elf.of(name), 4))[0]
    Path(log).write_bytes(uc.mem_read(word("arm_log"), word("arm_size")))
    ran, asks, _, live, most = machine.now()
    print(f'{{"game":{size},"stack":{deepest},"instructions":{ran},"allocations":{asks},"held":{live - size},"most_held":{most - size},"seconds":{time.monotonic() - begun:.0f}}}')
    if deepest > 10000:
        sys.exit("the stack goes deeper than the console's")


main(*sys.argv[1:])
