"""The Playdate profile. The core and the country's picture are built for the console's own
processor, a whole journey is played on it, and every budget in PLAYDATE.md is judged.

    python3 perf/playdate.py LABEL        a row for perf/LEDGER.md and a new LABEL.json
    python3 perf/playdate.py --dry        the same, and nothing written

It wants the target and an emulator, neither of which the rest of the project needs:
    rustup target add thumbv7em-none-eabihf
    python3 -m venv ENV && ENV/bin/pip install unicorn==2.1.4     and run with ENV/bin/python

Instructions are counted exactly and time is not: there is no console here. A budget is judged
at two cycles an instruction. Heap and stack are the 32-bit build's own.
"""
import argparse
import ctypes
import datetime
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
PROBE = HERE / "playdate"
TARGET = "thumbv7em-none-eabihf"
CLOCK = 168e6
PACE = 2  # cycles an instruction, for judging
BASE, STACK, DATA, STOP = 0x60000000, 0x20000000, 0x70000000, 0x10000000
STACK_ROOM = 1 << 18  # far more than there is, so that what is too deep is measured and not lost
PAINT = b"\xa5"

# As PLAYDATE.md sets them, before anything was measured
BUDGETS = dict(frame_ms=20, turn_ms=5, stack=6 * 1024, one_stack=2000, journey=64 * 1024, core=2 << 20,
               pictures=8 << 20, step_asks=64, step_bytes=16 * 1024, save_ms=100, start_ms=1000)

os.environ["PATH"] = os.pathsep.join([os.environ["PATH"], f"{Path.home()}/.cargo/bin"])
parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
parser.add_argument("label", nargs="?")
parser.add_argument("--dry", action="store_true", help="print, and write nothing")
args = parser.parse_args()
if not args.dry and not (args.label and args.label.replace("-", "").isalnum()):
    parser.error("give a label of letters, digits and hyphens, or --dry")
dest = HERE / f"{args.label}.json"
if not args.dry and dest.exists():
    parser.error("choose a fresh label")
try:
    from unicorn import Uc, UcError, UC_ARCH_ARM, UC_HOOK_BLOCK, UC_MODE_MCLASS, UC_MODE_THUMB
    from unicorn.unicorn_py3.unicorn import uclib
    from unicorn.arm_const import (UC_ARM_REG_LR, UC_ARM_REG_PC, UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_SP,
                                   UC_CPU_ARM_CORTEX_M7)
except ImportError:
    parser.error("no unicorn for this python. Its lines are at the head of this file")
if missing := [t for t in ("cargo", "node", "cc") if not shutil.which(t)]:
    parser.error("not on PATH: " + ", ".join(missing))
sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True, cwd=PROBE).strip())
if not (sysroot / "lib/rustlib" / TARGET).exists():
    parser.error(f"this Rust has no {TARGET}: rustup target add {TARGET}")


def build(work):
    """The probe as an ELF, and how much stack each of its functions takes."""
    flags = f"-Clink-arg=-T{PROBE}/probe.ld -Zemit-stack-sizes"
    env = dict(os.environ, RUSTFLAGS=flags, RUSTC_BOOTSTRAP="1")  # for the stack sizes alone
    subprocess.run(["cargo", "build", "--locked", "--release", "--quiet", "--target", TARGET, "--target-dir", work],
                   cwd=PROBE, env=env, check=True)
    return (work / TARGET / "release/playdate-probe").read_bytes()


class Elf:
    def __init__(self, raw):
        head = struct.unpack_from("<16sHHIIIIIHHHHHH", raw)
        shoff, shentsize, shnum, shstr = head[6], head[11], head[12], head[13]
        rows = [struct.unpack_from("<10I", raw, shoff + i * shentsize) for i in range(shnum)]
        names = rows[shstr][4]
        self.sections = {}
        for row in rows:
            name = raw[names + row[0]:raw.index(b"\0", names + row[0])].decode()
            self.sections.setdefault(name, []).append(row)
        self.image = [(r[3], raw[r[4]:r[4] + r[5]]) for r in rows if r[2] & 2 and r[1] == 1]
        self.end = max(r[3] + r[5] for r in rows if r[2] & 2)
        table, strings = self.sections[".symtab"][0], self.sections[".strtab"][0][4]
        self.symbols, self.functions = {}, {}
        for at in range(table[4], table[4] + table[5], 16):
            name, value, _, info, _, _ = struct.unpack_from("<IIIBBH", raw, at)
            text = raw[strings + name:raw.index(b"\0", strings + name)].decode()
            if text and not text.startswith("$"):
                self.symbols[text] = value
                if info & 15 == 2:
                    self.functions[value & ~1] = text
        self.stacks = {}
        for row in self.sections.get(".stack_sizes", []):
            at, end = row[4], row[4] + row[5]
            while at < end:
                where, = struct.unpack_from("<I", raw, at)
                at += 4
                much = shift = 0
                while True:
                    much |= (raw[at] & 127) << shift
                    shift += 7
                    at += 1
                    if raw[at - 1] < 128:
                        break
                self.stacks[self.functions.get(where & ~1, hex(where))] = much

    def bytes_of(self, name):
        return sum(r[5] for r in self.sections.get(name, []))


class Console:
    """A processor with the probe in it. `call` runs one function and says what it took."""

    def __init__(self, elf, work):
        self.elf = elf
        self.uc = uc = Uc(UC_ARCH_ARM, UC_MODE_THUMB | UC_MODE_MCLASS)
        uc.ctl_set_cpu_model(UC_CPU_ARM_CORTEX_M7)
        span = (elf.end - BASE + 0xFFFF) & ~0xFFFF
        uc.mem_map(BASE, span)
        uc.mem_map(STACK, STACK_ROOM)
        uc.mem_map(STOP, 0x1000)
        image = bytearray(max(at + len(b) for at, b in elf.image) - BASE)
        for at, data in elf.image:
            image[at - BASE:at - BASE + len(data)] = data
            uc.mem_write(at, data)
        library = work / "count.so"
        subprocess.run(["cc", "-O2", "-shared", "-fPIC", "-o", library, PROBE / "count.c"], check=True)
        self.count = ctypes.CDLL(str(library))
        self.kept = (ctypes.create_string_buffer(bytes(image), len(image)), (ctypes.c_uint16 * (len(image) // 2 + 1))())
        self.count.count_from(self.kept[0], ctypes.c_uint32(BASE), ctypes.c_uint32(len(image)), self.kept[1])
        self.counted = ctypes.c_uint64.in_dll(self.count, "counted")
        hook = ctypes.c_size_t()
        # Past the binding, whose own hooks are Python and far too slow for this
        failed = uclib.uc_hook_add(uc._uch, ctypes.byref(hook), ctypes.c_int(UC_HOOK_BLOCK),
                                           ctypes.cast(self.count.count_block, ctypes.c_void_p), None,
                                           ctypes.c_uint64(1), ctypes.c_uint64(0))
        assert failed == 0
        self.paint = PAINT * STACK_ROOM
        self.deepest = {}

    def call(self, name, *values, stack=True):
        uc = self.uc
        if stack:
            uc.mem_write(STACK, self.paint)
        for reg, value in zip((UC_ARM_REG_R0, UC_ARM_REG_R1), values):
            uc.reg_write(reg, value)
        uc.reg_write(UC_ARM_REG_SP, STACK + STACK_ROOM)
        uc.reg_write(UC_ARM_REG_LR, STOP | 1)
        before = self.counted.value
        try:
            uc.emu_start(self.elf.symbols[name] | 1, STOP)
        except UcError as error:
            sys.exit(f"{name} stopped at {uc.reg_read(UC_ARM_REG_PC):#x}: {error}")
        if stack:
            deep = STACK_ROOM - (len(self.paint) - len(bytes(uc.mem_read(STACK, STACK_ROOM)).lstrip(PAINT)))
            self.deepest[name] = max(self.deepest.get(name, 0), deep)
        return self.counted.value - before

    def heap(self):
        return struct.unpack("<4I", self.uc.mem_read(self.elf.symbols["HEAP_COUNT"], 16))

    def result(self):
        return self.uc.reg_read(UC_ARM_REG_R0)


def spread(values):
    values = sorted(values)
    return dict(median=median(values), p99=values[int(len(values) * 0.99)], most=values[-1])


def ms(instructions, pace=PACE):
    return instructions * pace / CLOCK * 1000


def play(console, out):
    """The whole journey, a turn at a time, as a shell would take it."""
    room = DATA - 0x100000
    console.uc.mem_map(room, 0x10000)
    start = console.call("probe_start", 42)
    began = console.heap()
    turns = {}
    parts = ("probe_tell", "probe_changed", "probe_glance", "probe_entities", "probe_parts")
    costs, held = {p: [] for p in parts}, []
    for kind, command in json.loads((out / "turns.json").read_text()):
        console.uc.mem_write(room, command.encode())
        console.call("probe_command", room, len(command), stack=False)
        before = console.heap()
        took = [console.call(p) for p in parts]
        after = console.heap()
        for p, n in zip(parts, took):
            costs[p].append(n)
        held.append(after[2])
        turns.setdefault(kind, []).append((sum(took), after[0] - before[0], after[1] - before[1], after[2] - before[2]))
    peak = console.heap()[3]
    save = console.call("probe_save")
    length = console.result()
    console.call("probe_save_text", stack=False)
    text = bytes(console.uc.mem_read(console.result(), length))
    saving = console.heap()[3]
    if text != (out / "save.json").read_bytes():
        sys.exit("the console did not end the journey where the browser does")
    opened = console.call("probe_open")
    console.call("probe_saved", stack=False)
    whole = console.heap()[2]
    console.call("probe_put_down", stack=False)
    shown = console.heap()[2]
    console.call("probe_forget", stack=False)
    world = console.heap()[2]
    kinds = {}
    for kind, rows in turns.items():
        cost, asks, size, kept = zip(*rows)
        over = dict(turn=sum(ms(n) > BUDGETS["turn_ms"] for n in cost), asks=sum(n > BUDGETS["step_asks"] for n in asks),
                    bytes=sum(n > BUDGETS["step_bytes"] for n in size))
        kinds[kind] = dict(turns=len(rows), over=over, instructions=spread(cost), asks=spread(asks), bytes=spread(size), kept=sum(kept))
    every = [r[0] for rows in turns.values() for r in rows]
    return dict(start=start, opened=opened, save=save, save_bytes=length, turns=len(every), kinds=kinds, every=spread(every),
                over_turns=sum(ms(n) > BUDGETS["turn_ms"] for n in every),
                parts={p[6:]: dict(sum=sum(v), **spread(v)) for p, v in costs.items()},
                heap=dict(world=world, first=began[2] - world, most=max(held) - world, last=held[-1] - world,
                          peak=peak, saving=saving, state=whole - shown, shown=shown - world))


PASSES = ("mix", "ground", "blocks", "stands", "outline", "develop", "figures")


def draw(console, out):
    """The country from many places, each checked against the web's own picture of it."""
    data = (out / "scenes.bin").read_bytes()
    index = json.loads((out / "scenes.json").read_text())
    console.uc.mem_map(DATA, (len(data) + 0xFFFF) & ~0xFFFF)
    console.uc.mem_write(DATA, data)
    rows = []
    for scene in index["scenes"]:
        console.call("draw_begin", DATA, scene["scene"])
        took = {p: console.call("draw_" + p) for p in PASSES}
        got = bytes(console.uc.mem_read(console.elf.symbols["FRAME"], 52 * 240))
        want = data[scene["want"]:scene["want"] + 52 * 240]
        wrong = (int.from_bytes(got, "big") ^ int.from_bytes(want, "big")).bit_count()
        rows.append(dict(map=scene["map"], pose=scene["pose"], people=scene["figures"], instructions=sum(took.values()),
                         wrong=wrong / 96000, **took))
    whole = [r["instructions"] for r in rows]
    poses = {}
    for r in rows:
        poses.setdefault(r["pose"], []).append(r["instructions"])
    return dict(pictures=len(rows), maps=index["maps"], instructions=spread(whole),
                over=sum(ms(n) > BUDGETS["frame_ms"] for n in whole),
                over_at_one=sum(ms(n, 1) > BUDGETS["frame_ms"] for n in whole),
                people_apart=spread([r["instructions"] - r["figures"] for r in rows]),
                passes={p: spread([r[p] for r in rows]) for p in PASSES},
                poses={p: spread(v) for p, v in poses.items()},
                worst=sorted(rows, key=lambda r: -r["instructions"])[:3],
                wrong=spread([r["wrong"] for r in rows]), sizes=index["sizes"])


def judge(played, drawn, stacks):
    steps = played["kinds"]["a step"]
    core = max(v for k, v in stacks["deepest"].items() if k.startswith("probe_"))
    art = max(s["all"] for s in drawn["sizes"])
    return [
        ("the picture, worst of all", ms(drawn["instructions"]["most"]), BUDGETS["frame_ms"], "ms"),
        ("a turn, worst of all", ms(played["every"]["most"]), BUDGETS["turn_ms"], "ms"),
        ("stack, the core at its deepest", core, BUDGETS["stack"], "B"),
        ("stack, the largest one function", stacks["largest"][0][1], BUDGETS["one_stack"], "B"),
        ("heap, a journey at its most", played["heap"]["most"], BUDGETS["journey"], "B"),
        ("heap, the core with world and graph", played["heap"]["peak"], BUDGETS["core"], "B"),
        ("pictures kept for the heaviest map", art, BUDGETS["pictures"], "B"),
        ("a step, allocations at worst", steps["asks"]["most"], BUDGETS["step_asks"], ""),
        ("a step, bytes asked at worst", steps["bytes"]["most"], BUDGETS["step_bytes"], "B"),
        ("saving", ms(played["save"]), BUDGETS["save_ms"], "ms"),
        ("starting", ms(played["start"]), BUDGETS["start_ms"], "ms"),
    ]


def row(data):
    core, picture, steps = data["core"], data["picture"], data["core"]["kinds"]["a step"]
    cells = [
        f"[{data['label']}]({data['label']}.json)",
        " / ".join(f"{ms(picture['instructions'][k]):.1f}" for k in ("median", "most")),
        f"{picture['over']} of {picture['pictures']}",
        " / ".join(f"{ms(core['every'][k]):.1f}" for k in ("median", "p99", "most")),
        f"{core['over_turns']} of {core['turns']}",
        " / ".join(f"{steps['asks'][k]:,.0f}" for k in ("median", "p99", "most")),
        " / ".join(f"{steps['bytes'][k]:,.0f}" for k in ("median", "p99", "most")),
        f"{core['heap']['state']:,} + {core['heap']['shown']:,}", f"{core['heap']['peak']:,}",
        f"{max(s['all'] for s in picture['sizes']):,}",
        f"{max(v for k, v in data['stack']['deepest'].items() if k.startswith('probe_')):,}",
        f"{sum(v['met'] for v in data['verdicts'])} of {len(data['verdicts'])}",
    ]
    return "| " + " | ".join(cells) + " |\n"


def main():
    began = time.time()
    # Kept between runs, so that only what has changed is built again
    work = Path(tempfile.gettempdir()) / "strata-playdate"
    work.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as fresh:
        out = Path(fresh)
        # The scenes and the build want nothing of each other
        scenes = subprocess.Popen(["node", PROBE / "scenes.mjs", ROOT / "web/strata.wasm", ROOT / "tests/journey.json", out])
        elf = Elf(build(work))
        if scenes.wait():
            sys.exit("scenes.mjs failed")
        console = Console(elf, out)
        played = play(console, out)
        drawn = draw(console, out)
    stacks = dict(deepest=console.deepest, largest=sorted(elf.stacks.items(), key=lambda s: -s[1])[:12])
    code = {n: elf.bytes_of("." + n) for n in ("text", "rodata", "data", "bss")}
    verdicts = judge(played, drawn, stacks)
    data = dict(label=args.label, date=datetime.date.today().isoformat(), rust=subprocess.check_output(["rustc", "--version"], text=True, cwd=PROBE).strip(),
                clock=CLOCK, pace=PACE, budgets=BUDGETS, code=code, core=played, picture=drawn, stack=stacks,
                verdicts=[dict(what=w, is_=a, budget=b, unit=u, met=a <= b) for w, a, b, u in verdicts],
                seconds=round(time.time() - began, 1))
    for what, is_, budget, unit in verdicts:
        shown = f"{is_:,.1f}" if isinstance(is_, float) else f"{is_:,}"
        print(f"{'met ' if is_ <= budget else 'MISS'}  {what:38} {shown:>12} {unit:2} of {budget:,}")
    print(json.dumps(data, indent=1) if args.dry else f"{data['seconds']} s")
    if not args.dry:
        dest.write_text(json.dumps(data, indent=1) + "\n")
        ledger = HERE / "LEDGER.md"
        text, mark = ledger.read_text(), "<!-- playdate.py puts its next row here -->\n"
        assert text.count(mark) == 1, "the ledger has lost its place for this"
        ledger.write_text(text.replace(mark, row(data) + mark))


main()
