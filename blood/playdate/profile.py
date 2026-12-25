#!/usr/bin/env python3
"""Phase 22 real-hardware profiler runner & summarizer for Playdate PDU1-Y011515.

Usage (requires unlocked macOS session so Disk Arbitration allows /Volumes/PLAYDATE):
    python3 blood/playdate/profile.py run
    python3 blood/playdate/profile.py summarize target/blood/playdate/profile.tsv target/blood/playdate/art/manifest.json
"""
import argparse
import glob
import json
import os
import select
import shutil
import subprocess
import sys
import termios
import time
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[2]
SDK = Path(os.environ.get("PLAYDATE_SDK_PATH", Path.home() / "Developer/PlaydateSDK"))
PDUTIL = SDK / "bin/pdutil"
MOUNT = Path("/Volumes/PLAYDATE")
DEVICE_PY = ROOT / "playdate/device.py"
OUT_DIR = ROOT / "target/blood/playdate"
PDX_SRC = OUT_DIR / "StrataBlood.pdx"
MANIFEST = OUT_DIR / "art/manifest.json"
PROFILE_DST = OUT_DIR / "profile.tsv"
SCREEN_DST = OUT_DIR / "hw-screen.png"
BUNDLE_ID = "com.rastreus.strata.bloodland"

MAP_IDS = [
    "doorstep", "doorstep_pier", "shallows", "cottage", "cairn_study",
    "grown", "conservatory", "stone", "loom_vault", "deep", "sky", "quiet_rim",
]
PASSES = ("prep", "mix", "ground", "blocks", "stands", "outline", "develop", "figures", "present")

# Phase 15 Rust shell hardware baseline on PDU1-Y011515 (PLAN.md phase 15, Doorstep)
P15_RUST = {
    "opening_render_median_ms": 49.026,
    "opening_render_worst_ms": 62.362,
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


def find_device():
    matches = sorted(glob.glob("/dev/cu.usbmodemPDU1_*"))
    if not matches:
        raise RuntimeError("No Playdate USB serial device found (/dev/cu.usbmodemPDU1_*)")
    return matches[0]


def open_serial(dev):
    fd = os.open(dev, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
    attrs = termios.tcgetattr(fd)
    attrs[0] = 0
    attrs[1] = 0
    attrs[2] = termios.CS8 | termios.CREAD | termios.CLOCAL
    attrs[3] = 0
    attrs[4] = termios.B115200
    attrs[5] = termios.B115200
    termios.tcsetattr(fd, termios.TCSANOW, attrs)
    return fd


def strip_appledouble(path: Path):
    for p in path.rglob("._*"):
        p.unlink()


def stats_ms(us_list):
    if not us_list:
        return None
    s = sorted(v / 1000.0 for v in us_list)
    n = len(s)
    p99 = s[min(n - 1, int(round(0.99 * (n - 1))))]
    return {
        "count": n,
        "min_ms": round(s[0], 3),
        "median_ms": round(median(s), 3),
        "p99_ms": round(p99, 3),
        "worst_ms": round(s[-1], 3),
        "over_20ms": sum(1 for v in s if v > 20.0),
    }


def summarize_tsv(tsv_path: Path, manifest_path: Path):
    manifest = json.loads(manifest_path.read_text()) if manifest_path.exists() else {"maps": []}
    bytes_by_map = {m["id"]: m["bytes"] for m in manifest.get("maps", [])}
    load_ms_by_map = {}
    rows_by_map = {}
    sweep_rows = []
    mismatches = 0
    pose_total = 0

    lines = tsv_path.read_text().splitlines()
    if not lines or not lines[0].startswith("tag\tmap\tid\t"):
        sys.exit(f"bad TSV header in {tsv_path}")
    for line in lines[1:]:
        if not line.strip():
            continue
        cols = line.split("\t")
        tag, map_name, pid = cols[0], cols[1], int(cols[2])
        if tag == "map":
            load_ms_by_map[map_name] = round(int(cols[4 - 1]) / 1000.0, 2)
            continue
        rec = {
            "tag": tag,
            "map": map_name,
            "id": pid,
            "prep": int(cols[3]),
            "mix": int(cols[4]),
            "ground": int(cols[5]),
            "blocks": int(cols[6]),
            "stands": int(cols[7]),
            "outline": int(cols[8]),
            "develop": int(cols[9]),
            "figures": int(cols[10]),
            "present": int(cols[11]),
            "render": int(cols[12]),
            "draw": int(cols[13]),
            "hash_ok": int(cols[14]),
        }
        if map_name == "doorstep_sweep":
            sweep_rows.append(rec)
        else:
            pose_total += 1
            if rec["hash_ok"] != 1:
                mismatches += 1
            rows_by_map.setdefault(map_name, []).append(rec)

    print(f"=== Phase 22 Hardware Summary (PDU1-Y011515, REAL CONSOLE TIMINGS) ===")
    print(f"Phase A poses verified: {pose_total}, hash mismatches vs Rust Arm dump: {mismatches}")
    print("\nPer-map render (ms, vs 20 ms budget):")
    print(f"{'Map':15} {'Bytes':>10} {'Load ms':>8} {'N':>3} {'min':>7} {'median':>7} {'p99':>7} {'worst':>7} {'Over 20':>8}  Passes med (g/st/o/b/d/f)")
    per_map = {}
    for mid in MAP_IDS:
        rs = rows_by_map.get(mid, [])
        if not rs:
            continue
        st = stats_ms([r["render"] for r in rs])
        pm = {p: round(median([r[p] for r in rs]) / 1000.0, 3) for p in PASSES}
        per_map[mid] = {"bytes": bytes_by_map.get(mid, 0), "load_ms": load_ms_by_map.get(mid, 0.0), "render": st, "passes_median_ms": pm}
        print(
            f"{mid:15} {bytes_by_map.get(mid,0):10,} {load_ms_by_map.get(mid,0.0):8.1f} {st['count']:3d} "
            f"{st['min_ms']:7.3f} {st['median_ms']:7.3f} {st['p99_ms']:7.3f} {st['worst_ms']:7.3f} "
            f"{st['over_20ms']:>3}/{st['count']:<4} "
            f"{pm['ground']:.2f}/{pm['stands']:.2f}/{pm['outline']:.2f}/{pm['blocks']:.2f}/{pm['develop']:.2f}/{pm['figures']:.2f}"
        )

    moving = [r for r in sweep_rows if r["tag"].startswith("sweep_")]
    benches = {r["tag"]: r for r in sweep_rows if r["tag"].startswith("bench_")}
    print("\nDoorstep 98-frame sweep vs Phase 15 Rust baseline:")
    if sweep_rows:
        sm = stats_ms([r["render"] for r in moving]) if moving else None
        print(f"  Moving sweep render: Blood {sm['median_ms']:.3f} med / {sm['worst_ms']:.3f} worst ms ({sm['over_20ms']}/{sm['count']} >20 ms)  "
              f"vs Rust P15 {P15_RUST['sweep_render_median_ms']:.3f} med / {P15_RUST['sweep_render_worst_ms']:.3f} worst ms")
        for bname in ("bench_rest", "bench_step", "bench_turn"):
            if bname in benches:
                br = benches[bname]
                print(f"  {bname:12}: Blood {br['render']/1000.0:.3f} ms render / {br['draw']/1000.0:.3f} ms draw  "
                      f"vs Rust P15 {P15_RUST[bname + '_render_ms']:.3f} ms render")
        print("\n  Per-pass medians / worsts (ms, 98 Doorstep sweep frames) vs Phase 15 Rust:")
        print(f"  {'Pass':10} {'Blood med':>10} {'Rust med':>10} {'Blood worst':>12} {'Rust worst':>12}")
        for p in ("ground", "stands", "outline", "blocks", "develop", "figures", "prep", "present", "mix"):
            ps = stats_ms([r[p] for r in sweep_rows])
            print(f"  {p:10} {ps['median_ms']:10.3f} {P15_RUST['passes_median_ms'][p]:10.3f} "
                  f"{ps['worst_ms']:12.3f} {P15_RUST['passes_worst_ms'][p]:12.3f}")

    summary_path = tsv_path.with_suffix(".json")
    summary_path.write_text(json.dumps({
        "evidence": "real_hardware_PDU1-Y011515",
        "poses_verified": pose_total,
        "hash_mismatches": mismatches,
        "per_map": per_map,
        "sweep_moving_render": stats_ms([r["render"] for r in moving]) if moving else None,
        "sweep_passes": {p: stats_ms([r[p] for r in sweep_rows]) for p in PASSES} if sweep_rows else None,
        "phase15_rust_baseline": P15_RUST,
    }, indent=2) + "\n")
    print(f"\nwrote {summary_path}")
    if mismatches:
        sys.exit(f"FAIL: {mismatches} hardware hash mismatches")


def cmd_run(_args):
    if not PDX_SRC.is_dir():
        sys.exit(f"missing {PDX_SRC}; run: sh blood/playdate/build.sh device")
    subprocess.run(["python3", str(DEVICE_PY), "datadisk"], check=True)
    if not (MOUNT / "Games/Strata.pdx").is_dir():
        sys.exit("expected /Volumes/PLAYDATE/Games/Strata.pdx to already exist")
    dst_pdx = MOUNT / "Games/StrataBlood.pdx"
    dst_data = MOUNT / "Data" / BUNDLE_ID
    if dst_pdx.exists():
        shutil.rmtree(dst_pdx)
    if dst_data.exists():
        shutil.rmtree(dst_data)
    shutil.copytree(PDX_SRC, dst_pdx)
    strip_appledouble(dst_pdx)
    crash_before = (MOUNT / "crashlog.txt").stat().st_size if (MOUNT / "crashlog.txt").exists() else 0
    subprocess.run(["python3", str(DEVICE_PY), "eject"], check=True)

    dev = find_device()
    print(f"Launching /Games/StrataBlood.pdx on {dev}...")
    subprocess.run([str(PDUTIL), dev, "run", "/Games/StrataBlood.pdx"], check=True)

    fd = open_serial(dev)
    log_lines = []
    try:
        buf = bytearray()
        deadline = time.monotonic() + 240.0
        done = False
        while time.monotonic() < deadline and not done:
            r, _, _ = select.select([fd], [], [], 0.25)
            if r:
                try:
                    chunk = os.read(fd, 16384)
                    if chunk:
                        buf.extend(chunk)
                        while b"\n" in buf:
                            raw_line, _, rest = buf.partition(b"\n")
                            buf = bytearray(rest)
                            txt = raw_line.decode("utf-8", errors="replace").rstrip("\r")
                            if "[P22]" in txt:
                                print(txt, flush=True)
                                log_lines.append(txt)
                                if "[P22] done" in txt or "[P22] ERROR" in txt:
                                    done = True
                except BlockingIOError:
                    pass
        if not done:
            raise RuntimeError("Timed out waiting for [P22] done over serial")
    finally:
        os.close(fd)

    (OUT_DIR / "hw-serial.log").write_text("\n".join(log_lines) + "\n")
    subprocess.run(["python3", str(DEVICE_PY), "info"], check=True)
    subprocess.run(["python3", str(DEVICE_PY), "screen", str(SCREEN_DST)], check=True)

    # Pull profile.tsv, verify crashlog unchanged, and restore console cleanly.
    subprocess.run(["python3", str(DEVICE_PY), "datadisk"], check=True)
    crash_after = (MOUNT / "crashlog.txt").stat().st_size if (MOUNT / "crashlog.txt").exists() else 0
    if crash_after != crash_before:
        print(f"WARNING: crashlog.txt grew from {crash_before} to {crash_after} bytes", file=sys.stderr)
    remote_tsv = MOUNT / "Data" / BUNDLE_ID / "profile.tsv"
    if remote_tsv.exists():
        shutil.copy2(remote_tsv, PROFILE_DST)
    else:
        raise RuntimeError(f"missing {remote_tsv}")
    shutil.rmtree(dst_pdx, ignore_errors=True)
    shutil.rmtree(dst_data, ignore_errors=True)
    assert (MOUNT / "Games/Strata.pdx").is_dir(), "Strata.pdx missing!"
    subprocess.run(["python3", str(DEVICE_PY), "eject"], check=True)
    summarize_tsv(PROFILE_DST, MANIFEST)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(dest="cmd", required=True)
    sub.add_parser("run").set_defaults(func=cmd_run)
    ps = sub.add_parser("summarize")
    ps.add_argument("tsv", type=Path)
    ps.add_argument("manifest", type=Path, nargs="?", default=MANIFEST)
    ps.set_defaults(func=lambda a: summarize_tsv(a.tsv, a.manifest))
    args = p.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
