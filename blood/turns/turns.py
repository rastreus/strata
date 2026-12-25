"""What a turn costs the console, counted on its own processor: the core's Arm build, run in an
emulator over cases of the gate that play the game.

    strata-oracle corpus journey | python turns.py TURNS.elf [EVERY] > verdict.json

It takes one case in EVERY, checks what Blood told and saved in each as gate.mjs does, and fails
if a turn takes over 5 ms, or a step or a turn of a battle over 64 allocations or 16 KB. As in
perf/playdate.py, instructions are counted exactly, a turn is judged at two cycles to each, and
only the step itself is counted: not the reading of the save, nor the writing.

It wants unicorn 2.1.4, which gate.sh puts in target/unicorn.
"""
import collections
import ctypes
import json
import re
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

from unicorn import Uc, UcError, UC_ARCH_ARM, UC_HOOK_BLOCK, UC_HOOK_CODE, UC_MODE_MCLASS, UC_MODE_THUMB
from unicorn.unicorn_py3.unicorn import uclib
from unicorn.arm_const import (UC_ARM_REG_LR, UC_ARM_REG_PC, UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3,
                               UC_ARM_REG_SP, UC_CPU_ARM_CORTEX_M7)

CLOCK, PACE = 168e6, 2
TURN_MS, STEP_ASKS, STEP_BYTES = 5, 64, 16 * 1024
BASE, STACK, ROOM, STOP = 0x60000000, 0x20000000, 0x70000000, 0x10000000
STACK_ROOM, BUFFER = 1 << 16, 1 << 20
PLAY, END, SAME = 15, 6, 0xFFFFFFFF
COUNT = Path(__file__).resolve().parents[2] / "perf/playdate/count.c"


def corpus(stream):
    """The cases of the gate, as gate.mjs reads them."""
    def run():
        return stream.read(struct.unpack("<I", stream.read(4))[0])
    while True:
        label, kind = run().decode(), stream.read(1)[0]
        stream.read(8)
        raw, answers = run(), []
        for _ in range(stream.read(1)[0]):
            stream.read(1)
            size, = struct.unpack("<I", stream.read(4))
            answers.append(raw if size == SAME else stream.read(size))
        if kind == END:
            return
        if kind == PLAY:
            yield label, raw, answers[0]


class Elf:
    def __init__(self, raw):
        head = struct.unpack_from("<16sHHIIIIIHHHHHH", raw)
        rows = [struct.unpack_from("<10I", raw, head[6] + i * head[11]) for i in range(head[12])]
        # What is loaded, and how far it reaches with what is only set aside.
        self.image = [(r[3], raw[r[4]:r[4] + r[5]]) for r in rows if r[2] & 2 and r[1] != 8]
        self.end = max(r[3] + r[5] for r in rows if r[2] & 2)
        self.symbols = {}
        table = next(r for r in rows if r[1] == 2)
        strings = rows[table[6]][4]
        for at in range(table[4], table[4] + table[5], 16):
            name, value = struct.unpack_from("<II", raw, at)
            text = raw[strings + name:raw.index(b"\0", strings + name)].decode()
            self.symbols[re.sub(r"\$[0-9a-f]{32}$", "", text)] = value

    def of(self, name):
        found = [v for n, v in self.symbols.items() if n == name or n.endswith("_" + name)]
        assert len(found) == 1, f"{len(found)} functions called {name}"
        return found[0]


class Console:
    def __init__(self, elf, work):
        self.elf, self.uc = elf, Uc(UC_ARCH_ARM, UC_MODE_THUMB | UC_MODE_MCLASS)
        uc = self.uc
        uc.ctl_set_cpu_model(UC_CPU_ARM_CORTEX_M7)
        uc.mem_map(BASE, (elf.end - BASE + 0xFFFF) & ~0xFFFF)
        uc.mem_map(STACK, STACK_ROOM)
        uc.mem_map(STOP, 0x1000)
        uc.mem_map(ROOM, 2 * BUFFER)
        image = bytearray(max(at + len(b) for at, b in elf.image) - BASE)
        for at, data in elf.image:
            image[at - BASE:at - BASE + len(data)] = data
            uc.mem_write(at, data)
        library = Path(work) / "count.so"
        subprocess.run(["cc", "-O2", "-shared", "-fPIC", "-o", library, COUNT], check=True)
        count = ctypes.CDLL(str(library))
        self.kept = (ctypes.create_string_buffer(bytes(image), len(image)), (ctypes.c_uint16 * (len(image) // 2 + 1))())
        count.count_from(self.kept[0], ctypes.c_uint32(BASE), ctypes.c_uint32(len(image)), self.kept[1])
        self.counted = ctypes.c_uint64.in_dll(count, "counted")
        hook = ctypes.c_size_t()
        assert uclib.uc_hook_add(uc._uch, ctypes.byref(hook), ctypes.c_int(UC_HOOK_BLOCK), ctypes.cast(count.count_block, ctypes.c_void_p),
                                 None, ctypes.c_uint64(1), ctypes.c_uint64(0)) == 0
        step = elf.of("strata.step.game") & ~1
        uc.hook_add(UC_HOOK_CODE, self.enter, begin=step, end=step)
        self.back = None
        self.took = []

    def now(self):
        return (self.counted.value, *struct.unpack("<4I", self.uc.mem_read(self.elf.of("heap_count"), 16)))

    def enter(self, uc, at, size, user):
        back = uc.reg_read(UC_ARM_REG_LR) & ~1
        if self.back is None:
            # There is one place that takes a step, so it always comes back to the same one.
            self.back = back
            uc.hook_add(UC_HOOK_CODE, self.leave, begin=back, end=back)
        assert back == self.back
        self.began = self.now()

    def leave(self, uc, at, size, user):
        self.took.append([b - a for a, b in zip(self.began, self.now())])

    def play(self, raw):
        """One case: what Blood wrote, and what each step of it took."""
        uc, self.took = self.uc, []
        uc.mem_write(ROOM, raw)
        for reg, value in ((UC_ARM_REG_R0, ROOM), (UC_ARM_REG_R1, len(raw)), (UC_ARM_REG_R2, ROOM + BUFFER), (UC_ARM_REG_R3, BUFFER),
                           (UC_ARM_REG_SP, STACK + STACK_ROOM), (UC_ARM_REG_LR, STOP | 1)):
            uc.reg_write(reg, value)
        try:
            uc.emu_start(self.elf.of("gate_play") | 1, STOP)
        except UcError as error:
            sys.exit(f"stopped at {uc.reg_read(UC_ARM_REG_PC):#x}: {error}, after {raw[:raw.index(0)]}")
        length = ctypes.c_int32(uc.reg_read(UC_ARM_REG_R0)).value
        return bytes(uc.mem_read(ROOM + BUFFER, max(length, 0)))


def scene(save):
    return re.search(rb'"mode":"(\w+)"', save)[1], re.search(rb'"map_id":"(\w+)"', save)[1]


def fought(word, save):
    """Whether a command is a turn of a battle that is not over."""
    return re.match("Battle|Confirm|Cancel", word) and scene(save)[0] == b"Battle" and json.loads(save)["battle"]["outcome"] == "Ongoing"


def spread(values):
    values = sorted(values)
    return dict(median=values[len(values) // 2], p99=values[int(len(values) * 0.99)], most=values[-1]) if values else None


def main():
    elf = Elf(Path(sys.argv[1]).read_bytes())
    every = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    turns, steps, blows, dear, cases = [], [], [], [], 0
    kinds = collections.defaultdict(list)
    with tempfile.TemporaryDirectory() as work:
        console = Console(elf, work)
        for n, (label, raw, want) in enumerate(corpus(sys.stdin.buffer)):
            if n % every:
                continue
            cases += 1
            got = console.play(raw)
            assert got == want, f"{label}: the console's build does not play as Rust does"
            words, save = raw.split(b"\0", 1)
            after = want.split(b"\n")[1::2]
            before = [save, *after]
            for i, (word, took) in enumerate(zip(words.decode().split("\n"), console.took, strict=True)):
                cost, asks, size = took[:3]
                turns.append(cost)
                kinds[word.split("|")[0]].append(cost)
                dear.append((cost, asks, size, f"{label}: {word}, turn {json.loads(after[i])['turn']} " + want.split(b"\n")[2 * i].decode()))
                if word.startswith("Move") and scene(before[i]) == scene(after[i]) and scene(after[i])[0] == b"Overworld":
                    steps.append((cost, asks, size))
                if fought(word, before[i]):
                    blows.append((cost, asks, size))
        held = console.now()[4]
    ms = lambda n: round(n * PACE / CLOCK * 1000, 3)
    dear.sort(reverse=True)
    worst = dict(turn_ms=ms(max(turns)), step_asks=max((s[1] for s in steps), default=0), step_bytes=max((s[2] for s in steps), default=0),
                 battle_ms=ms(max((b[0] for b in blows), default=0)), battle_asks=max((b[1] for b in blows), default=0),
                 battle_bytes=max((b[2] for b in blows), default=0))
    print(json.dumps(dict(
        cases=cases, turns=len(turns), instructions=spread(turns), ms={k: ms(v) for k, v in spread(turns).items()},
        steps=len(steps), step=dict(instructions=spread([s[0] for s in steps]), asks=spread([s[1] for s in steps]), bytes=spread([s[2] for s in steps])),
        battle=dict(turns=len(blows), instructions=spread([b[0] for b in blows]), asks=spread([b[1] for b in blows]), bytes=spread([b[2] for b in blows])),
        kinds={k: dict(count=len(v), **spread(v)) for k, v in kinds.items()}, worst=worst, dearest=[dict(ms=ms(d[0]), asks=d[1], bytes=d[2], what=d[3][:160]) for d in dear[:6]],
        heap=held)))
    over = [f"{k} {worst[k]} is over {most}" for k, most in (("turn_ms", TURN_MS), ("step_asks", STEP_ASKS), ("step_bytes", STEP_BYTES),
                                                             ("battle_asks", STEP_ASKS), ("battle_bytes", STEP_BYTES)) if worst[k] > most]
    if over:
        sys.exit("; ".join(over))


main()
