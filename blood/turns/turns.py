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
import sys
import tempfile
from pathlib import Path

from unicorn import UC_HOOK_CODE
from unicorn.arm_const import UC_ARM_REG_LR

from arm import BUFFER, END, ROOM, SAME, Elf, Machine, ms, spread

TURN_MS, STEP_ASKS, STEP_BYTES = 5, 64, 16 * 1024
PLAY = 15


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


class Console(Machine):
    def __init__(self, elf, work):
        super().__init__(elf, work)
        step = elf.of("strata.step.game") & ~1
        self.uc.hook_add(UC_HOOK_CODE, self.enter, begin=step, end=step)
        self.back = None
        self.took = []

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
        self.took = []
        self.uc.mem_write(ROOM, raw)
        length = ctypes.c_int32(self.run("gate_play", ROOM, len(raw), ROOM + BUFFER, BUFFER)).value
        return bytes(self.uc.mem_read(ROOM + BUFFER, max(length, 0)))


def scene(save):
    return re.search(rb'"mode":"(\w+)"', save)[1], re.search(rb'"map_id":"(\w+)"', save)[1]


def fought(word, save):
    """Whether a command is a turn of a battle that is not over."""
    return re.match("Battle|Confirm|Cancel", word) and scene(save)[0] == b"Battle" and json.loads(save)["battle"]["outcome"] == "Ongoing"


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
