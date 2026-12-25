"""The ten budgets of PLAYDATE.md that are not the picture's, judged on the console's own processor
over the whole recorded journey, as perf/playdate.py judges the Rust.

    strata-oracle corpus console | python budgets.py SHELL.elf [SCENES.json] > verdict.json

`shell/shell.blood` plays the journey through the seam and says at its desk what it is about to
do. Between one saying and the next, everything is counted: instructions, what is asked of the
heap, and how deep the stack goes. All that it hands over is held to the Rust. SCENES.json is
perf/playdate/scenes.mjs's, for the pictures, which are the shell's own and not Blood's. Without
it only the answers are checked and nothing is judged.
"""
import collections
import json
import struct
import sys
import tempfile
from pathlib import Path

from unicorn import UC_HOOK_CODE
from unicorn.arm_const import UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_SP

from arm import END, ROOM, STACK, STACK_ROOM, Elf, Machine, ms, spread

WATCH = 16
TOLD, NEW, PAGE, WRITTEN, FRESH, KIND, DONE = 0, 1, 2, 3, 4, 8, 255
# As shell.blood says what it is about to do
ASIDE, TELL, CHANGED, GLANCE, ENTITIES, PARTS, BEGIN, SAVE, OPEN = range(9)
TURN = {TELL: "tell", CHANGED: "changed", GLANCE: "glance", ENTITIES: "entities", PARTS: "parts"}
ONCE = {BEGIN: "start", SAVE: "save", OPEN: "open"}
PAINT = b"\xa5"
BUDGETS = dict(turn_ms=5, stack=6 * 1024, journey=64 * 1024, core=2 << 20, pictures=8 << 20, step_asks=64,
               step_bytes=16 * 1024, save_ms=100, start_ms=1000)


class Shell(Machine):
    def __init__(self, elf, work, rows):
        super().__init__(elf, work)
        self.rows = rows
        self.doing, self.turn, self.turns, self.once = ASIDE, {}, [], collections.defaultdict(list)
        self.deepest = collections.Counter()
        self.held, self.fresh, self.page, self.handed = 0, None, None, collections.Counter()
        for name, watch in (("desk_at", self.at), ("desk_give", self.give)):
            where = elf.of(name) & ~1
            self.uc.hook_add(UC_HOOK_CODE, watch, begin=where, end=where)

    def at(self, uc, *_):
        what, sp = uc.reg_read(UC_ARM_REG_R0), uc.reg_read(UC_ARM_REG_SP)
        now = self.now()
        if self.doing != ASIDE:
            took = [b - a for a, b in zip(self.began, now)][:3]
            under = bytes(uc.mem_read(STACK, self.top - STACK))
            self.deepest[TURN.get(self.doing) or ONCE[self.doing]] = max(
                self.deepest[TURN.get(self.doing) or ONCE[self.doing]], len(under.lstrip(PAINT)))
            if self.doing in TURN:
                self.turn[TURN[self.doing]] = took
                if self.doing == PARTS:
                    # A shell can also look when it has told nothing. That is no turn.
                    if "tell" in self.turn:
                        self.held = max(self.held, now[3])
                        self.turns.append(self.turn)
                    self.turn = {}
            else:
                self.once[ONCE[self.doing]].append(took)
        if what != ASIDE:
            # Everything under the shell is painted, and what is no longer paint was stood on.
            self.top = sp
            uc.mem_write(STACK, PAINT * (sp - STACK))
        self.doing, self.began = what, self.now()

    def expect(self, what):
        kind, said = next(self.rows)
        assert kind == what, f"after {len(self.turns)} turns Rust hands over {kind} and Blood {what}"
        return said

    def give(self, uc, *_):
        what = uc.reg_read(UC_ARM_REG_R0)
        got = bytes(uc.mem_read(uc.reg_read(UC_ARM_REG_R1), uc.reg_read(UC_ARM_REG_R2)))
        self.handed[what] += 1
        if what == NEW:
            said = self.expect(NEW)
            assert all(g >= s for g, s in zip(got, said, strict=True)), "a part is new and Blood does not say so"
            self.fresh = self.expect(FRESH)
            self.page = self.expect(PAGE) or self.fresh
            return
        want = (self.fresh if what == FRESH else self.page if what == PAGE else
                self.expect(WRITTEN) or self.fresh if what == WRITTEN else self.expect(what))
        assert got == want or want.startswith(b"invalid save json") and got.startswith(b"invalid save json"), \
            f"after {len(self.turns)} turns the console's build hands over another {what} than Rust"


def scripts(stream):
    """Every script of the corpus, and a reader for what Rust hands over to it."""
    def run():
        return stream.read(struct.unpack("<I", stream.read(4))[0])

    kinds = []

    def rows():
        while True:
            what = stream.read(1)[0]
            said = run()
            if what == KIND:
                kinds.append(said.decode())
                continue
            yield what, said
            if what == DONE:
                return
    while True:
        run()
        kind = stream.read(1)[0]
        stream.read(8)
        raw = run()
        assert stream.read(1)[0] == 0
        if kind == END:
            return
        assert kind == WATCH
        kinds.clear()
        yield raw, rows(), kinds


def main():
    elf = Elf(Path(sys.argv[1]).read_bytes())
    handed, stack = collections.Counter(), collections.Counter()
    for raw, rows, kinds in scripts(sys.stdin.buffer):
        with tempfile.TemporaryDirectory() as work:
            shell = Shell(elf, work, rows)
            shell.uc.mem_write(ROOM, raw)
            shell.run("shell_play", ROOM, len(raw))
            shell.expect(DONE)
        handed += shell.handed
        for what, deep in shell.deepest.items():
            stack[what] = max(stack[what], deep)
    if len(sys.argv) < 3:
        return print(json.dumps(dict(handed=sum(handed.values()), stack=stack)))
    turns = collections.defaultdict(list)
    for kind, turn in zip(kinds, shell.turns, strict=True):
        turns[kind].append([sum(n) for n in zip(*turn.values())])
    every = [t[0] for rows in turns.values() for t in rows]
    steps = turns["a step"]
    once = {k: v[0][0] for k, v in shell.once.items()}
    art = max(s["all"] for s in json.loads(Path(sys.argv[2]).read_text())["sizes"])
    verdicts = [
        ("a turn, worst of all", ms(max(every)), BUDGETS["turn_ms"], "ms"),
        ("stack, the core at its deepest", max(stack.values()), BUDGETS["stack"], "B"),
        ("heap, a journey at its most", shell.held, BUDGETS["journey"], "B"),
        ("heap, the core with world and graph", shell.now()[4], BUDGETS["core"], "B"),
        ("pictures kept for the heaviest map", art, BUDGETS["pictures"], "B"),
        ("a step, allocations at worst", max(s[1] for s in steps), BUDGETS["step_asks"], ""),
        ("a step, bytes asked at worst", max(s[2] for s in steps), BUDGETS["step_bytes"], "B"),
        ("saving", ms(once["save"]), BUDGETS["save_ms"], "ms"),
        ("starting", ms(once["start"]), BUDGETS["start_ms"], "ms"),
    ]
    print(json.dumps(dict(
        turns=len(every), instructions=spread(every), ms={k: ms(v) for k, v in spread(every).items()},
        kinds={k: dict(turns=len(v), instructions=spread([r[0] for r in v]), asks=spread([r[1] for r in v]), bytes=spread([r[2] for r in v]))
               for k, v in turns.items()},
        parts={p: spread([t[p][0] for t in shell.turns]) for p in TURN.values()}, stack=stack, opening_ms=ms(once["open"]),
        image=elf.end - 0x60000000, handed=sum(handed.values()),
        verdicts=[dict(what=w, is_=a, budget=b, unit=u, met=a <= b) for w, a, b, u in verdicts])))
    over = [f"{w}: {a} {u} is over {b}" for w, a, b, u in verdicts if a > b]
    if over:
        sys.exit("; ".join(over))


if __name__ == "__main__":
    main()
