"""Phase 22 pixel-exact Arm differential verifier.

Runs the frozen Rust Arm probe (`perf/playdate`) and the Blood Arm probe (`blood/picture`)
in Unicorn Cortex-M7 across all 213 poses:
  1. Dumps canonical Rust Arm frames (2,658,240 B) and per-pose FNV-1a 32-bit hashes.
  2. Verifies Blood `picture.blood` on `scenes.bin` (Test A): 0 byte diffs / 0 bit diffs.
  3. Verifies Blood `land.blood` + `picture.blood` on all 12 streamed `maps/<id>.bin` (Test B):
     0 byte diffs / 0 bit diffs.
  4. Opens the save behind each pose through the seam and stages it with `picture.land.prepare`,
     as a shell does (Test C), and holds that to what the browser's view staged and to the Rust
     renderer over the same tables. The Doorstep sweep is drawn so too, and gets its hashes here.
  5. Draws the same scenes from places the journey never stood (Test D): on the edges and in the
     corners of a map, along it, slantwise and between, with the figures close to and half hidden.
     No frames are kept of these. The Rust renderer draws each one beside Blood.
  6. Checks every map `.bin` is <= 8,388,608 B.
"""
import ctypes
import json
import math
import random
import struct
import subprocess
import sys
import tempfile
from pathlib import Path
from statistics import median

from unicorn import Uc, UcError, UC_ARCH_ARM, UC_HOOK_BLOCK, UC_MODE_MCLASS, UC_MODE_THUMB
from unicorn.unicorn_py3.unicorn import uclib
from unicorn.arm_const import (
    UC_ARM_REG_LR,
    UC_ARM_REG_PC,
    UC_ARM_REG_R0,
    UC_ARM_REG_R1,
    UC_ARM_REG_R2,
    UC_ARM_REG_R3,
    UC_ARM_REG_SP,
    UC_CPU_ARM_CORTEX_M7,
)

ROOT = Path(__file__).resolve().parents[2]
COUNT_C = ROOT / "perf/playdate/count.c"
FRAME_BYTES = 52 * 240
CLOCK = 168e6
PACE = 2
BASE = 0x6000_0000
STACK = 0x2000_0000
STACK_ROOM = 1 << 18
STOP = 0x1000_0000
DATA_BASE = 0x7000_0000
CANVAS_BASE = 0x8000_0000
POSE_BASE = 0x8100_0000
MAX_MAP_BYTES = json.loads((ROOT / "perf/budgets.json").read_text())["budgets"]["pictures"]

MAP_IDS = [
    "doorstep", "doorstep_pier", "shallows", "cottage", "cairn_study",
    "grown", "conservatory", "stone", "loom_vault", "deep", "sky", "quiet_rim",
]


def fnv1a_32(data: bytes) -> int:
    h = 2166136261
    for b in data:
        h = ((h ^ b) * 16777619) & 0xFFFF_FFFF
    return h


def ms(instr: int) -> float:
    return instr * PACE / CLOCK * 1000.0


def spread(vals):
    s = sorted(vals)
    return dict(median=s[len(s) // 2], p99=s[int(len(s) * 0.99)], most=s[-1])


class Elf:
    def __init__(self, path: Path):
        raw = path.read_bytes()
        head = struct.unpack_from("<16sHHIIIIIHHHHHH", raw)
        shoff, shentsize, shnum, shstr = head[6], head[11], head[12], head[13]
        rows = [struct.unpack_from("<10I", raw, shoff + i * shentsize) for i in range(shnum)]
        names = rows[shstr][4]
        sections = {}
        for row in rows:
            name = raw[names + row[0]:raw.index(b"\0", names + row[0])].decode()
            sections.setdefault(name, []).append(row)
        self.image = [(r[3], raw[r[4]:r[4] + r[5]]) for r in rows if r[2] & 2 and r[1] == 1]
        self.end = max(r[3] + r[5] for r in rows if r[2] & 2)
        table, strings = sections[".symtab"][0], sections[".strtab"][0][4]
        self.symbols = {}
        for at in range(table[4], table[4] + table[5], 16):
            name, value, _, _, _, _ = struct.unpack_from("<IIIBBH", raw, at)
            text = raw[strings + name:raw.index(b"\0", strings + name)].decode()
            if text and not text.startswith("$"):
                self.symbols[text] = value


class Runner:
    def __init__(self, elf: Elf, work: Path):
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
        lib_path = work / f"count-{elf.end:x}.so"
        if not lib_path.exists():
            subprocess.run(["cc", "-O2", "-shared", "-fPIC", "-o", str(lib_path), str(COUNT_C)], check=True)
        self.count = ctypes.CDLL(str(lib_path))
        self.kept = (
            ctypes.create_string_buffer(bytes(image), len(image)),
            (ctypes.c_uint16 * (len(image) // 2 + 1))(),
        )
        self.count.count_from(self.kept[0], ctypes.c_uint32(BASE), ctypes.c_uint32(len(image)), self.kept[1])
        self.counted = ctypes.c_uint64.in_dll(self.count, "counted")
        hook = ctypes.c_size_t()
        assert uclib.uc_hook_add(
            uc._uch, ctypes.byref(hook), ctypes.c_int(UC_HOOK_BLOCK),
            ctypes.cast(self.count.count_block, ctypes.c_void_p), None,
            ctypes.c_uint64(1), ctypes.c_uint64(0),
        ) == 0

    def call(self, name: str, *args: int):
        uc = self.uc
        sp = STACK + STACK_ROOM
        if len(args) > 4:
            # Push extra args (5th+) in reverse onto stack, keeping 8-byte alignment
            extra = args[4:]
            pad = (len(extra) + 1) & ~1
            sp -= pad * 4
            for i, v in enumerate(extra):
                uc.mem_write(sp + i * 4, struct.pack("<I", v & 0xFFFF_FFFF))
        for reg, v in zip((UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3), args[:4]):
            uc.reg_write(reg, v & 0xFFFF_FFFF)
        uc.reg_write(UC_ARM_REG_SP, sp)
        uc.reg_write(UC_ARM_REG_LR, STOP | 1)
        before = self.counted.value
        try:
            uc.emu_start(self.elf.symbols[name] | 1, STOP)
        except UcError as err:
            sys.exit(f"{name} stopped at {uc.reg_read(UC_ARM_REG_PC):#x}: {err}")
        return uc.reg_read(UC_ARM_REG_R0), self.counted.value - before


PASSES = ("mix", "ground", "blocks", "stands", "outline", "develop", "figures")


def cmd_rust_dump(rust_elf: Path, scenes_dir: Path, out_frames: Path, out_hashes: Path):
    data = (scenes_dir / "scenes.bin").read_bytes()
    scenes = json.loads((scenes_dir / "scenes.json").read_text())["scenes"]
    with tempfile.TemporaryDirectory() as work:
        r = Runner(Elf(rust_elf), Path(work))
        r.uc.mem_map(DATA_BASE, (len(data) + 0xFFFF) & ~0xFFFF)
        r.uc.mem_write(DATA_BASE, data)
        frames = bytearray()
        hashes = []
        totals = []
        by_pass = {p: [] for p in PASSES}
        for s in scenes:
            r.call("draw_begin", DATA_BASE, s["scene"])
            took = 0
            for p in PASSES:
                _, n = r.call("draw_" + p)
                by_pass[p].append(n)
                took += n
            totals.append(took)
            got = bytes(r.uc.mem_read(r.elf.symbols["FRAME"], FRAME_BYTES))
            frames.extend(got)
            hashes.append(fnv1a_32(got))
    out_frames.write_bytes(frames)
    out_hashes.write_text(json.dumps({
        "count": len(scenes),
        "frame_bytes": FRAME_BYTES,
        "total_bytes": len(frames),
        "fnv32": hashes,
        "instructions": spread(totals),
        "passes": {p: spread(v) for p, v in by_pass.items()},
    }, indent=2) + "\n")
    sp = spread(totals)
    print(json.dumps({
        "rust_dump": len(scenes),
        "bytes": len(frames),
        "median_ms_2cy": round(ms(sp["median"]), 2),
        "worst_ms_2cy": round(ms(sp["most"]), 2),
    }))


def check_diff(label: str, idx: int, map_id: str, got: bytes, want: bytes):
    if got != want:
        diff_bytes = sum(a != b for a, b in zip(got, want))
        diff_bits = (int.from_bytes(got, "big") ^ int.from_bytes(want, "big")).bit_count()
        first_off = next(i for i, (a, b) in enumerate(zip(got, want)) if a != b)
        sys.exit(
            f"FAIL [{label}] pose {idx} ({map_id}): {diff_bytes} byte diffs, {diff_bits} bit diffs "
            f"(first at byte {first_off}: got {got[first_off]:#04x} want {want[first_off]:#04x})"
        )


def lives(path: Path):
    raw = path.read_bytes()
    magic, count = struct.unpack_from("<2I", raw)
    assert magic == 0x3156494C
    off = 8
    for _ in range(count):
        map_idx, kind, which, ask_len, pay_len = struct.unpack_from("<5I", raw, off)
        off += 20
        asking = raw[off:off + ask_len]
        off += (ask_len + 3) & ~3
        yield map_idx, kind, which, asking, raw[off:off + pay_len]
        off += pay_len
    assert off == len(raw)


def check_live(r: Runner, rust: Runner, frame_off: int, art_dir: Path, rust_frames: bytes) -> dict:
    """Test C. The eye is worked out here in single precision and by the browser in double, so the two
    can differ in a last place. That much is allowed, measured, and then drawn with."""
    sweep = bytearray((art_dir / "sweep.bin").read_bytes())
    magic, sweeps, save_len, _ = struct.unpack_from("<4I", sweep)
    assert magic == 0x31505753 and len(sweep) == 16 + 20 * sweeps + save_len
    loaded, span, art = None, 0, b""
    returns = {27: 0, 33: 90, 39: 180, 45: 270}
    journey = same = swept = 0
    furthest = 0.0
    took = []
    for map_idx, kind, which, asking, payload in lives(art_dir / "live.bin"):
        name = MAP_IDS[map_idx]
        if map_idx != loaded:
            for one in (r, rust):
                if span:
                    one.uc.mem_unmap(DATA_BASE, span)
            art = (art_dir / "maps" / f"{name}.bin").read_bytes()
            span = (len(art) + 0xFFFF) & ~0xFFFF
            for one in (r, rust):
                one.uc.mem_map(DATA_BASE, span)
                one.uc.mem_write(DATA_BASE, art)
            loaded = map_idx
        label = "sweep, live" if kind else "journey, live"
        r.uc.mem_write(DATA_BASE, art)
        r.uc.mem_write(POSE_BASE, asking)
        told, n = r.call("pic_live_draw", CANVAS_BASE, DATA_BASE, len(art), POSE_BASE, len(asking))
        got = bytes(r.uc.mem_read(CANVAS_BASE + frame_off, FRAME_BYTES))
        assert told == fnv1a_32(got), f"{label} {which} ({name}): the save did not open"
        took.append(n)

        # The Rust renderer over what Blood staged.
        staged = bytes(r.uc.mem_read(DATA_BASE, len(art)))
        scene = struct.unpack_from("<I", staged, 4)[0]
        rust.uc.mem_write(DATA_BASE, staged)
        rust.call("draw_begin", DATA_BASE, scene)
        for step in PASSES:
            rust.call("draw_" + step)
        check_diff(label + ", against Rust", which, name, got, bytes(rust.uc.mem_read(rust.elf.symbols["FRAME"], FRAME_BYTES)))

        # What the browser's view staged, from the same eye. All of it is compared, since most of what
        # is staged wrong would not show from here.
        eye = staged[scene + 4:scene + 40]
        furthest = max(furthest, *(abs(a - b) for a, b in zip(struct.unpack("<9f", eye), struct.unpack_from("<9f", payload, 12))))
        assert furthest < 1e-5, f"{label} {which} ({name}): the eye is {furthest} away"
        r.uc.mem_write(DATA_BASE, art)
        r.uc.mem_write(POSE_BASE, payload[:12] + eye + payload[48:])
        r.call("pic_land_draw", CANVAS_BASE, DATA_BASE, len(art), POSE_BASE, len(payload))
        viewed = bytes(r.uc.mem_read(DATA_BASE, len(art)))
        if viewed != staged:
            at = next(i for i, (a, b) in enumerate(zip(staged, viewed)) if a != b)
            sys.exit(f"FAIL [{label}] {which} ({name}): staged byte {at} is {staged[at]:#04x}, and {viewed[at]:#04x} from the view")
        check_diff(label + ", against the view", which, name, got, bytes(r.uc.mem_read(CANVAS_BASE + frame_off, FRAME_BYTES)))
        if kind:
            if which in returns:
                assert struct.unpack_from("<3f", asking) == (9, 10, returns.pop(which))
                reference = ROOT / "playdate/fixtures/post-move" / f"{which}.bin"
                frame = reference.read_bytes()
                assert len(frame) == FRAME_BYTES
                check_diff("Rust shell return", which, name, frame, got)
            struct.pack_into("<I", sweep, 16 + 20 * which + 16, told)
            swept += 1
        else:
            same += got == rust_frames[which * FRAME_BYTES:(which + 1) * FRAME_BYTES]
            journey += 1
    for one in (r, rust):
        one.uc.mem_unmap(DATA_BASE, span)
    assert not returns, f"missing return poses {returns}"
    assert swept == sweeps
    struct.pack_into("<I", sweep, 12, 1)
    (art_dir / "sweep.bin").write_bytes(sweep)
    return dict(live_journey=journey, live_journey_same_as_reference=same, live_sweep=swept,
                live_eye_furthest=furthest, live_instructions=spread(took))


def draw(r: Runner, size: int, scene: int):
    r.call("pic_pass_begin", CANVAS_BASE, DATA_BASE, size, scene)
    return {p: r.call("pic_pass_" + p, CANVAS_BASE, *(() if p in ("mix", "outline", "develop") else (DATA_BASE, size)))[1]
            for p in PASSES}


def check_hard(r: Runner, rust: Runner, frame_off: int, data: bytes, scenes: list) -> dict:
    """Test D. `data` is under both renderers already. PAD in picture.blood is the 16 tiles a map goes
    on for past its edge, and from a corner a slanted ray leaves even those."""
    toss = random.Random(27)
    off_map = figures = 0
    for i, s in enumerate(scenes):
        at = s["scene"]
        cols, rows = (n - 32 for n in struct.unpack_from("<2i", data, struct.unpack_from("<I", data, at)[0]))
        for turn in range(2):
            x, y = toss.uniform(0, cols), toss.uniform(0, rows)
            if turn == 0:
                x, y = toss.choice((0.02, x, cols - 0.02)), toss.choice((0.02, y, rows - 0.02))
            eighth = toss.randrange(8)
            yaw = eighth * math.pi / 4 if toss.random() < 0.7 else toss.uniform(0, 2 * math.pi)
            fx, fy = round(math.sin(yaw), 9), round(-math.cos(yaw), 9)
            eye = struct.pack("<7f", x, y, yaw, fx, fy, -fy, fx)
            first, count = struct.unpack_from("<2I", data, at + 48)
            stood = bytearray(data[first:first + 28 * count])
            for n in range(count):
                ahead, aside = toss.uniform(0.35, 3), toss.uniform(-0.6, 0.6)
                struct.pack_into("<3f", stood, 28 * n, x + fx * ahead - fy * aside, y + fy * ahead + fx * aside, toss.uniform(0, 0.4))
            for one in (r, rust):
                one.uc.mem_write(DATA_BASE + at + 4, eye)
                one.uc.mem_write(DATA_BASE + first, bytes(stood))
            draw(r, len(data), at)
            rust.call("draw_begin", DATA_BASE, at)
            for step in PASSES:
                rust.call("draw_" + step)
            check_diff(f"hard, at {x:.2f},{y:.2f} facing {math.degrees(yaw):.0f}", i, s["map"],
                       bytes(r.uc.mem_read(CANVAS_BASE + frame_off, FRAME_BYTES)),
                       bytes(rust.uc.mem_read(rust.elf.symbols["FRAME"], FRAME_BYTES)))
            far = [(x + 14 * (fx - side * fy) + 16, y + 14 * (fy + side * fx) + 16) for side in (-1, 1)]
            off_map += any(not (0 <= a < cols + 32 and 0 <= b < rows + 32) for a, b in far)
            figures += count
            for one in (r, rust):
                one.uc.mem_write(DATA_BASE + at + 4, data[at + 4:at + 32])
                one.uc.mem_write(DATA_BASE + first, data[first:first + 28 * count])
    assert off_map > 50 and figures > 100, f"only {off_map} looks off the map and {figures} figures"
    return dict(hard_poses=2 * len(scenes), hard_off_the_map=off_map, hard_figures=figures)


def cmd_verify(blood_elf: Path, rust_elf: Path, scenes_dir: Path, art_dir: Path, rust_frames_path: Path, out_json: Path):
    rust_frames = rust_frames_path.read_bytes()
    scenes_data = (scenes_dir / "scenes.bin").read_bytes()
    scenes = json.loads((scenes_dir / "scenes.json").read_text())["scenes"]
    assert len(rust_frames) == len(scenes) * FRAME_BYTES

    # Verify manifest <= 8 MB resident per map
    manifest = json.loads((art_dir / "manifest.json").read_text())
    for m in manifest["maps"]:
        assert m["bytes"] <= MAX_MAP_BYTES, f"{m['id']}.bin ({m['bytes']} B) exceeds 8 MB"

    with tempfile.TemporaryDirectory() as work:
        r = Runner(Elf(blood_elf), Path(work))
        canvas_size, _ = r.call("pic_canvas_size")
        canvas_span = (canvas_size + 0xFFFF) & ~0xFFFF
        r.uc.mem_map(CANVAS_BASE, canvas_span)
        frame_off, _ = r.call("pic_frame_offset", CANVAS_BASE)

        # --- Test A: scenes.bin through pic_draw + per-pass instruction counts ---
        data_span = (len(scenes_data) + 0xFFFF) & ~0xFFFF
        r.uc.mem_map(DATA_BASE, data_span)
        r.uc.mem_write(DATA_BASE, scenes_data)
        totals = []
        by_pass = {p: [] for p in PASSES}
        for i, s in enumerate(scenes):
            took = draw(r, len(scenes_data), s["scene"])
            for p in PASSES:
                by_pass[p].append(took[p])
            totals.append(sum(took.values()))
            got = bytes(r.uc.mem_read(CANVAS_BASE + frame_off, FRAME_BYTES))
            want = rust_frames[i * FRAME_BYTES:(i + 1) * FRAME_BYTES]
            check_diff("scenes.bin", i, s["map"], got, want)

        rust = Runner(Elf(rust_elf), Path(work))
        rust.uc.mem_map(DATA_BASE, data_span)
        rust.uc.mem_write(DATA_BASE, scenes_data)
        hard = check_hard(r, rust, frame_off, scenes_data, scenes)
        for one in (r, rust):
            one.uc.mem_unmap(DATA_BASE, data_span)

        # --- Test B: All 12 streamed STM1 maps through land.blood + picture.blood ---
        poses_raw = (art_dir / "poses.bin").read_bytes()
        magic, pose_count, map_count, has_hashes = struct.unpack_from("<4I", poses_raw, 0)
        assert magic == 0x31505453 and pose_count == len(scenes) and map_count == 12
        r.uc.mem_map(POSE_BASE, 0x10000)

        off = 16
        loaded_idx = -1
        map_span = 0
        map_len = 0
        land_verified = 0
        land_totals = []
        for _ in range(pose_count):
            map_idx, pose_kind, _, global_idx, exp_hash, pay_len = struct.unpack_from("<HBBIII", poses_raw, off)
            off += 16
            payload = poses_raw[off:off + pay_len]
            off += pay_len
            if map_idx != loaded_idx:
                if map_span:
                    r.uc.mem_unmap(DATA_BASE, map_span)
                mbytes = (art_dir / "maps" / f"{MAP_IDS[map_idx]}.bin").read_bytes()
                assert len(mbytes) <= MAX_MAP_BYTES
                map_len = len(mbytes)
                map_span = (map_len + 0xFFFF) & ~0xFFFF
                r.uc.mem_map(DATA_BASE, map_span)
                r.uc.mem_write(DATA_BASE, mbytes)
                loaded_idx = map_idx
            r.uc.mem_write(POSE_BASE, payload)
            got_hash, n = r.call("pic_land_draw", CANVAS_BASE, DATA_BASE, map_len, POSE_BASE, pay_len)
            land_totals.append(n)
            got = bytes(r.uc.mem_read(CANVAS_BASE + frame_off, FRAME_BYTES))
            want = rust_frames[global_idx * FRAME_BYTES:(global_idx + 1) * FRAME_BYTES]
            check_diff("streamed", global_idx, MAP_IDS[map_idx], got, want)
            if has_hashes:
                assert got_hash == exp_hash, f"hash mismatch pose {global_idx}: got {got_hash:#x} exp {exp_hash:#x}"
            land_verified += 1
        if map_span:
            r.uc.mem_unmap(DATA_BASE, map_span)

        # --- Test C: the way a shell comes to a picture ---
        live = check_live(r, rust, frame_off, art_dir, rust_frames)
        assert live["live_journey"] == len(scenes)

    sp = spread(totals)
    summary = {
        "scenes_poses_exact": len(scenes),
        "streamed_poses_exact": land_verified,
        "maps_checked": 12,
        "byte_diffs": 0,
        "bit_diffs": 0,
        "bytes_compared_each": len(scenes) * FRAME_BYTES,
        "canvas_bytes": canvas_size,
        "max_map_id": manifest["max_map_id"],
        "max_map_bytes": manifest["max_map_bytes"],
        "blood_instructions": sp,
        "blood_median_ms_2cy": round(ms(sp["median"]), 2),
        "blood_worst_ms_2cy": round(ms(sp["most"]), 2),
        "blood_passes": {p: spread(v) for p, v in by_pass.items()},
        "blood_land_draw_instructions": spread(land_totals),
        **hard,
        **live,
    }
    out_json.write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps(summary))


def main():
    mode = sys.argv[1]
    if mode == "rust-dump":
        cmd_rust_dump(Path(sys.argv[2]), Path(sys.argv[3]), Path(sys.argv[4]), Path(sys.argv[5]))
    elif mode == "verify":
        cmd_verify(*map(Path, sys.argv[2:8]))
    else:
        sys.exit(f"unknown mode: {mode}")


if __name__ == "__main__":
    main()
