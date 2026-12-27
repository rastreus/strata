#!/usr/bin/env python3
"""Times StrataBlood.pdx on a real Playdate over USB, and sums up what it wrote.

    python3 blood/playdate/profile.py run                   # build with gate.sh first
    python3 blood/playdate/profile.py run --pdx PDX --out TSV   # another checkout's build, to set beside it
    python3 blood/playdate/profile.py fetch                 # only the last part, after a run that broke off
    python3 blood/playdate/profile.py summarize TSV [MANIFEST]
    python3 blood/playdate/profile.py compare BASE.tsv OTHER.tsv [MORE.tsv ...]

The console has to be unlocked, and so has the Mac, or it does not mount the console's disk. A run
puts Games/StrataBlood.pdx and Data/com.rastreus.strata.bloodland there and takes both away again,
the second once what it has is safe here. It never touches Strata.pdx or its save.
"""
import argparse
import json
import os
import select
import shutil
import subprocess
import sys
import time
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "playdate"))
from device import MOUNT, PDUTIL, find_device, open_serial  # noqa: E402

DEVICE_PY = ROOT / "playdate/device.py"
OUT_DIR = ROOT / "target/blood/playdate"
PDX_SRC = OUT_DIR / "StrataBlood.pdx"
MANIFEST = OUT_DIR / "art/manifest.json"
PROFILE_DST = OUT_DIR / "profile.tsv"
SCREEN_DST = OUT_DIR / "hw-screen.png"
BUNDLE_ID = "com.rastreus.strata.bloodland"
POSES, SWEEP = 213, 98

MAP_IDS = [
    "doorstep", "doorstep_pier", "shallows", "cottage", "cairn_study",
    "grown", "conservatory", "stone", "loom_vault", "deep", "sky", "quiet_rim",
]
RENDER = ("mix", "ground", "blocks", "stands", "outline", "develop", "figures", "present")
PASSES = ("prep", "begin") + RENDER

# The Rust shell on the same console, from PLAN.md's phase 15. It timed the same 98 poses.
P15_RUST = {
    "sweep_render_median_ms": 44.795,
    "sweep_render_worst_ms": 62.016,
    "bench_rest_render_ms": 36.103,
    "bench_step_render_ms": 39.070,
    "bench_turn_render_ms": 38.589,
    "passes_median_ms": {
        "prep": 1.008, "mix": 0.243, "ground": 15.288, "blocks": 3.457,
        "stands": 14.627, "outline": 4.985, "develop": 3.002,
        "figures": 1.316, "present": 0.606,
    },
    "passes_worst_ms": {
        "prep": 1.560, "mix": 0.817, "ground": 28.415, "blocks": 5.708,
        "stands": 29.355, "outline": 8.149, "develop": 3.245,
        "figures": 17.478, "present": 0.819,
    },
}


def copy_bytes(src: Path, dst: Path):
    """Copies what is in a file and nothing else, and reads it back. `shutil.copy2` also brings the
    flags the console's disk gives its files, which macOS does not let one set here."""
    part = dst.with_name(dst.name + ".part")
    shutil.copyfile(src, part)
    if part.read_bytes() != src.read_bytes():
        raise RuntimeError(f"{dst} is not what {src} is")
    part.replace(dst)


def ours(mount: Path):
    return [mount / "Games/StrataBlood.pdx", mount / "Games/._StrataBlood.pdx",
            mount / "Data" / BUNDLE_ID, mount / "Data" / f"._{BUNDLE_ID}"]


def clear(mount: Path):
    def gone_already(_func, _path, info):
        if not issubclass(info[0], FileNotFoundError):  # macOS takes a ._ file with its own
            raise info[1]

    for path in ours(mount):
        if path.is_dir():
            shutil.rmtree(path, onerror=gone_already)
        else:
            path.unlink(missing_ok=True)
    left = [str(p) for p in ours(mount) if p.exists()]
    if left:
        raise RuntimeError(f"still on the console: {left}")


def put_on(mount: Path, pdx: Path):
    clear(mount)
    dst = mount / "Games/StrataBlood.pdx"
    for src in [pdx, *sorted(pdx.rglob("*"))]:
        to = dst / src.relative_to(pdx)
        if src.is_dir():
            to.mkdir()
        elif not src.name.startswith("._"):
            copy_bytes(src, to)
    for path in dst.rglob("._*"):
        path.unlink(missing_ok=True)


def take_off(mount: Path, tsv: Path):
    """Nothing is removed from the console before its times are here."""
    copy_bytes(mount / "Data" / BUNDLE_ID / "profile.tsv", tsv)
    clear(mount)


def refuse_if_locked():
    """While the Mac is locked, macOS neither opens a file on the console's disk nor lets the disk go,
    and says nothing: phase 27's runs waited in `mkdir` for ever. So it is asked for first."""
    said = subprocess.run(["/usr/sbin/ioreg", "-n", "Root", "-d1", "-w0"], capture_output=True, text=True, check=True).stdout
    if '"IOConsoleLocked" = Yes' in said:
        sys.exit("FAIL: the Mac is locked. Unlock it, and the console, and run this again.")


class Disk:
    """The console's disk, let go of however the work on it ends."""

    def __enter__(self):
        refuse_if_locked()
        if not (MOUNT / "Games").is_dir():
            subprocess.run([sys.executable, str(DEVICE_PY), "datadisk"], check=True)
        if not (MOUNT / "Games/Strata.pdx").is_dir():
            subprocess.run([sys.executable, str(DEVICE_PY), "eject"], check=True)
            raise RuntimeError("there is no Games/Strata.pdx on this console")
        return MOUNT

    def __exit__(self, *_):
        subprocess.run([sys.executable, str(DEVICE_PY), "eject"], check=True)


def crash_bytes(mount: Path):
    log = mount / "crashlog.txt"
    return log.stat().st_size if log.exists() else 0


def listen(dev: str, seconds: float):
    """What the game says until it is done, fails or takes too long."""
    fd = open_serial(dev)
    lines, buf = [], bytearray()
    deadline = time.monotonic() + seconds
    try:
        while time.monotonic() < deadline:
            if not select.select([fd], [], [], 0.25)[0]:
                continue
            try:
                buf.extend(os.read(fd, 16384))
            except BlockingIOError:
                continue
            *whole, rest = bytes(buf).split(b"\n")
            buf = bytearray(rest)
            for raw in whole:
                said = raw.decode("utf-8", errors="replace").rstrip("\r")
                if "[P22]" not in said:
                    continue
                print(said, flush=True)
                lines.append(said)
                if "[P22] done" in said:
                    return lines, None
                if "[P22] ERROR" in said:
                    return lines, said
        return lines, f"no [P22] done in {seconds:.0f} s"
    finally:
        os.close(fd)


def cmd_run(args):
    if not args.pdx.is_dir():
        sys.exit(f"missing {args.pdx}; run: sh blood/playdate/gate.sh")
    with Disk() as disk:
        put_on(disk, args.pdx)
        crash_before = crash_bytes(disk)
    dev = find_device()
    print(f"Launching /Games/StrataBlood.pdx on {dev}...")
    subprocess.run([str(PDUTIL), dev, "run", "/Games/StrataBlood.pdx"], check=True)
    said, wrong = listen(dev, 240.0)
    (OUT_DIR / "hw-serial.log").write_text("\n".join(said) + "\n")
    if not wrong:
        subprocess.run([sys.executable, str(DEVICE_PY), "info"], check=True)
        subprocess.run([sys.executable, str(DEVICE_PY), "screen", str(SCREEN_DST)], check=True)
    with Disk() as disk:
        crash_after = crash_bytes(disk)
        take_off(disk, args.out)
    if crash_after != crash_before:
        wrong = f"crashlog.txt went from {crash_before} to {crash_after} bytes"
    if wrong:
        sys.exit(f"FAIL: {wrong}")
    summarize_tsv(args.out, MANIFEST)


def cmd_fetch(_args):
    with Disk() as disk:
        take_off(disk, PROFILE_DST)
    print(f"wrote {PROFILE_DST}")
    summarize_tsv(PROFILE_DST, MANIFEST)


def stats_ms(us_list):
    s = sorted(v / 1000.0 for v in us_list)
    n = len(s)
    return {
        "count": n,
        "min_ms": round(s[0], 3),
        "median_ms": round(median(s), 3),
        "p99_ms": round(s[min(n - 1, int(round(0.99 * (n - 1))))], 3),
        "worst_ms": round(s[-1], 3),
        "over_20ms": sum(1 for v in s if v > 20.0),
    }


def read_tsv(path: Path):
    """The rows by name, and whether this is the first layout, of the morning of 2026-12-25. That one
    timed `begin` in with `mix`, left `present` out of `render`, and put 1 for a hash on every row,
    the sweep's and the maps' too, which had been held to nothing. All of that is set right here."""
    head, *lines = path.read_text().splitlines() or [""]
    names = head.split("\t")
    if names[:3] != ["tag", "map", "id"]:
        sys.exit(f"bad TSV header in {path}")
    first = "begin_us" not in names
    poses, sweep, loads = [], [], {}
    for line in filter(str.strip, lines):
        cols = line.split("\t")
        if len(cols) != len(names):
            sys.exit(f"a broken row in {path}: {line}")
        row = dict(zip(names, cols))
        if row["tag"] == "map":
            loads[row["map"]] = int(row["prep_us"]) / 1000.0
            continue
        rec = {p: int(row.get(p + "_us", 0)) for p in PASSES}
        rec.update(tag=row["tag"], map=row["map"], id=int(row["id"]), hash=row["hash_ok"])
        swept = row["map"] == "doorstep_sweep"
        if first and swept:
            rec["hash"] = "-"
        rec["render"] = sum(rec[p] for p in RENDER)
        if rec["render"] != int(row["render_us"]) + (rec["present"] if first else 0):
            sys.exit(f"the passes do not add up in {path}: {line}")
        (sweep if swept else poses).append(rec)
    return poses, sweep, loads, first


def row_of(label, st):
    return (f"{label:15} {st['count']:3d} {st['min_ms']:8.3f} {st['median_ms']:8.3f} {st['p99_ms']:8.3f} "
            f"{st['worst_ms']:8.3f} {st['over_20ms']:>4}/{st['count']}")


def summarize_tsv(tsv_path: Path, manifest_path: Path):
    poses, sweep, loads, first = read_tsv(tsv_path)
    manifest = json.loads(manifest_path.read_text()) if manifest_path.exists() else {"maps": []}
    bytes_by_map = {m["id"]: m["bytes"] for m in manifest["maps"]}
    everything = poses + sweep
    checked = [r for r in everything if r["hash"] in ("0", "1")]
    wrong = [r for r in checked if r["hash"] == "0"]

    print("=== Phase 22 on the console (PDU1-Y011515), times in ms ===")
    print(f"frames {len(everything)}: {len(checked)} held to the Rust renderer's hashes, {len(wrong)} differ, "
          f"{len(everything) - len(checked)} held to nothing")
    if first:
        print("first layout: `mix` has `begin` in it, and the sweep starts from another save than phase 15's")
    groups = {
        "all frames": everything,
        "journey": poses,
        **{f"at {t}" if t == "rest" else f"in a {t}": [r for r in poses if r["tag"] == t] for t in ("rest", "step", "turn")},
        "sweep, moving": [r for r in sweep if r["tag"].startswith("sweep_")],
    }
    print(f"\nrender, mix to present\n{'':15} {'n':>3} {'min':>8} {'median':>8} {'p99':>8} {'worst':>8} {'over 20':>8}")
    renders = {name: stats_ms([r["render"] for r in rows]) for name, rows in groups.items() if rows}
    for name, st in renders.items():
        print(row_of(name, st))
    per_map = {}
    print()
    for mid in MAP_IDS:
        rows = [r for r in poses if r["map"] == mid]
        if not rows:
            continue
        st = stats_ms([r["render"] for r in rows])
        per_map[mid] = {"bytes": bytes_by_map.get(mid, 0), "load_ms": round(loads.get(mid, 0.0), 2), "render": st,
                        "passes_median_ms": {p: round(median(r[p] for r in rows) / 1000.0, 3) for p in PASSES}}
        print(f"{row_of(mid, st)}   {per_map[mid]['bytes']:>9,} B in {per_map[mid]['load_ms']:.1f}")

    print(f"\n{'':10} {'journey':>17} {'sweep':>17} {'Rust, phase 15':>17}")
    passes = {name: {p: stats_ms([r[p] for r in rows]) for p in PASSES} for name, rows in (("journey", poses), ("sweep", sweep)) if rows}
    for p in PASSES:
        cells = [f"{passes[n][p]['median_ms']:8.3f} {passes[n][p]['worst_ms']:8.3f}" if n in passes else " " * 17 for n in ("journey", "sweep")]
        rust = f"{P15_RUST['passes_median_ms'][p]:8.3f} {P15_RUST['passes_worst_ms'][p]:8.3f}" if p in P15_RUST["passes_median_ms"] else f"{'not timed':>17}"
        print(f"{p:10} {cells[0]} {cells[1]} {rust}")
    benches = {r["tag"]: round(r["render"] / 1000.0, 3) for r in sweep if r["tag"].startswith("bench_")}
    for name, took in benches.items():
        print(f"{name:10} {took:8.3f}, Rust {P15_RUST[name + '_render_ms']:.3f}")
    if "sweep, moving" in renders:
        st = renders["sweep, moving"]
        print(f"moving     {st['median_ms']:8.3f} {st['worst_ms']:8.3f}, Rust "
              f"{P15_RUST['sweep_render_median_ms']:.3f} {P15_RUST['sweep_render_worst_ms']:.3f}")

    summary_path = tsv_path.with_suffix(".json")
    summary_path.write_text(json.dumps({
        "evidence": "real_hardware_PDU1-Y011515",
        "first_layout": first,
        "frames": len(everything),
        "held_to_a_hash": len(checked),
        "differ": len(wrong),
        "render": renders,
        "per_map": per_map,
        "passes": passes,
        "benches_ms": benches,
        "phase15_rust_baseline": P15_RUST,
    }, indent=2) + "\n")
    print(f"\nwrote {summary_path}")
    if wrong:
        sys.exit(f"FAIL: {len(wrong)} frames are not the reference's")
    if sorted(r["id"] for r in poses) != list(range(POSES)) or sorted(r["id"] for r in sweep) != list(range(SWEEP)):
        sys.exit(f"FAIL: {len(poses)} poses and {len(sweep)} of the sweep, and not {POSES} and {SWEEP}")
    if len(checked) != (POSES if first else POSES + SWEEP):
        sys.exit(f"FAIL: only {len(checked)} frames were held to a hash")


def compare_profiles(paths):
    reference = None
    runs = []
    for path in paths:
        poses, sweep, _, _ = read_tsv(path)
        frames = poses + sweep
        for rows, size in ((poses, POSES), (sweep, SWEEP)):
            if sorted(r["id"] for r in rows) != list(range(size)):
                sys.exit(f"{path}: incomplete or duplicate frame IDs")
        if any(r["hash"] != "1" for r in frames):
            sys.exit(f"{path}: unchecked or differing frame")
        keys = [(r["tag"], r["map"], r["id"]) for r in frames]
        if reference is None:
            reference = keys
        elif keys != reference:
            sys.exit(f"{path}: frame sequence differs from {paths[0]}")
        runs.append({
            "source": str(path),
            "journey": stats_ms([r["render"] for r in poses]),
            "all": stats_ms([r["render"] for r in frames]),
        })
    print(json.dumps({"evidence": "console profile TSV, render time", "runs": runs}, indent=2))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    pr = sub.add_parser("run")
    pr.add_argument("--pdx", type=Path, default=PDX_SRC)
    pr.add_argument("--out", type=Path, default=PROFILE_DST)
    pr.set_defaults(func=cmd_run)
    sub.add_parser("fetch").set_defaults(func=cmd_fetch)
    ps = sub.add_parser("summarize")
    ps.add_argument("tsv", type=Path)
    ps.add_argument("manifest", type=Path, nargs="?", default=MANIFEST)
    ps.set_defaults(func=lambda a: summarize_tsv(a.tsv, a.manifest))
    pc = sub.add_parser("compare", help="compare matching console captures offline")
    pc.add_argument("base", type=Path)
    pc.add_argument("others", type=Path, nargs="+")
    pc.set_defaults(func=lambda a: compare_profiles([a.base, *a.others]))
    args = p.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
