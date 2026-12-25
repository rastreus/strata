#!/usr/bin/env python3
"""Shared console budget gate across Blood Playdate and Blood WASM.

Enforces the exact 11 budgets from PLAYDATE.md (via perf/budgets.json) as one
shared law across both shipping Blood platforms. No budget number is weakened;
known misses remain reported plainly as MISS until Russell rules (Decision 18)
or the implementation changes.

Usage:
    python3 perf/budgets.py [--out FILE] [--strict] [--run-gates]
                            [--budgets FILE] [--playdate-dir DIR]
                            [--wasm-json FILE] [--no-rebuild]
"""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# Known misses recorded honestly (never weakened in perf/budgets.json or PLAYDATE.md), each with
# the most it has been recorded at. Both are counted and not timed, so they come out the same every
# run, and one that gets worse fails like any other miss. --strict fails on these too.
KNOWN_MISSES = {
    "playdate": {"frame_ms": 78.73},
    "wasm": {"journey": 169_744},
}

LABELS = [
    ("frame_ms", "The country, in a moving frame", "ms"),
    ("turn_ms", "A turn (worst)", "ms"),
    ("stack", "Stack, the core at its deepest", "B"),
    ("one_stack", "Stack, any one function", "B"),
    ("journey", "Heap, a journey", "B"),
    ("core", "Heap, core with world and graph", "B"),
    ("pictures", "Heap, pictures kept to hand", "B"),
    ("step_asks", "A step along a road, allocations", ""),
    ("step_bytes", "A step along a road, bytes", "B"),
    ("save_ms", "Saving", "ms"),
    ("start_ms", "Starting", "ms"),
]


def parse_playdate_md(md_path: Path) -> dict:
    """Parse the 11 budgets directly from PLAYDATE.md's '## The budgets' table."""
    text = md_path.read_text(encoding="utf-8")
    m = re.search(r"## The budgets\s+.*?\n(\|.*?)(?:\n\n|\Z)", text, re.S)
    if not m:
        raise ValueError(f"missing '## The budgets' table in {md_path}")
    rows = {}
    for line in m.group(1).splitlines():
        if not line.startswith("|") or "---" in line:
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) >= 2 and cells[0]:
            rows[cells[0]] = cells[1]

    def require_num(label: str, pattern: str) -> int:
        val = rows.get(label)
        if val is None:
            raise ValueError(f"missing row {label!r} in {md_path}")
        hit = re.search(pattern, val)
        if not hit:
            raise ValueError(f"cannot parse {label!r} value {val!r} with {pattern!r}")
        return int(hit.group(1).replace(",", ""))

    step_label = "A step along a road"
    return {
        "frame_ms": require_num("The country, in a moving frame", r"(\d+)\s*ms"),
        "turn_ms": require_num("A turn: `tell`, `changed`, and the parts that are new", r"(\d+)\s*ms"),
        "stack": require_num("Stack, the core at its deepest", r"(\d+)\s*KB") * 1024,
        "one_stack": require_num("Stack, any one function", r"([\d,]+)\s*bytes"),
        "journey": require_num("Heap, a journey", r"(\d+)\s*KB") * 1024,
        "core": require_num("Heap, the core with its world and graph", r"(\d+)\s*MB") * 1024 * 1024,
        "pictures": require_num("Heap, pictures kept to hand", r"(\d+)\s*MB") * 1024 * 1024,
        "step_asks": require_num(step_label, r"(\d+)\s*allocations"),
        "step_bytes": require_num(step_label, r"(\d+)\s*KB") * 1024,
        "save_ms": require_num("Saving", r"(\d+)\s*ms"),
        "start_ms": require_num("Starting", r"(\d+)\s*s") * 1000,
    }


def load_hardware_phase22(tsv_path: Path):
    """Optional Phase 22 real-hardware summary (separate evidence kind)."""
    if not tsv_path.is_file():
        return None
    lines = [l.split("\t") for l in tsv_path.read_text().splitlines() if l.strip()]
    if len(lines) < 2:
        return None
    head = lines[0]
    rows = [dict(zip(head, r)) for r in lines[1:]]
    # Same render definition as blood/playdate/profile.py: mix..figures + present
    if "render_us" in head and "tag" in head:
        vals = sorted(int(r["render_us"]) / 1000.0 for r in rows if r.get("tag") in {"rest", "step", "turn"})
    elif "render_us" in head:
        vals = sorted(int(r["render_us"]) / 1000.0 for r in rows if r.get("kind") != "sweep" and int(r["render_us"]) > 0)
    elif "kind" in head and "mix_us" in head and "present_us" in head:
        cols = ("mix_us", "ground_us", "blocks_us", "stands_us", "outline_us", "develop_us", "figures_us", "present_us")
        if not all(c in head for c in cols):
            return None
        vals = sorted(sum(int(r[c]) for c in cols) / 1000.0 for r in rows if r.get("kind") == "journey")
    else:
        return None
    if not vals:
        return None
    return {
        "frames": len(vals),
        "min_ms": round(vals[0], 3),
        "median_ms": round(vals[len(vals) // 2], 3),
        "most_ms": round(vals[-1], 3),
        "source": str(tsv_path.relative_to(ROOT)),
    }


def collect_playdate(pd_dir: Path, B: dict) -> dict:
    core_budgets = json.loads((pd_dir / "gate/budgets.json").read_text())
    frames_shell = json.loads((pd_dir / "gate/frames-shell.txt").read_text())
    verify = json.loads((pd_dir / "playdate/verify.json").read_text())
    manifest = json.loads((pd_dir / "playdate/art/manifest.json").read_text())

    by_what = {v["what"]: v["is_"] for v in core_budgets["verdicts"]}
    runtime_stack = int(by_what["stack, the core at its deepest"])
    static_stack = int(frames_shell["deepest"])
    max_fn_name, max_fn_bytes = max(frames_shell["largest"].items(), key=lambda kv: kv[1])
    max_map_bytes = int(manifest["max_map_bytes"])

    measured = {
        "frame_ms": (float(verify["blood_worst_ms_2cy"]), f"{verify['blood_median_ms_2cy']:.2f} med / {verify['blood_worst_ms_2cy']:.2f} worst ms (2 cy/instr)"),
        "turn_ms": (float(by_what["a turn, worst of all"]), f"{core_budgets['ms']['median']:.3f} med / {by_what['a turn, worst of all']:.3f} worst ms"),
        "stack": (max(runtime_stack, static_stack), f"{runtime_stack:,} rt / {static_stack:,} static B"),
        "one_stack": (int(max_fn_bytes), f"{max_fn_bytes:,} B ({max_fn_name})"),
        "journey": (int(by_what["heap, a journey at its most"]), f"{int(by_what['heap, a journey at its most']):,} B"),
        "core": (int(by_what["heap, the core with world and graph"]), f"{int(by_what['heap, the core with world and graph']):,} B peak"),
        "pictures": (max_map_bytes, f"{max_map_bytes:,} B ({manifest['max_map_id']}.bin)"),
        "step_asks": (int(by_what["a step, allocations at worst"]), f"{int(by_what['a step, allocations at worst'])} asks"),
        "step_bytes": (int(by_what["a step, bytes asked at worst"]), f"{int(by_what['a step, bytes asked at worst']):,} B"),
        "save_ms": (float(by_what["saving"]), f"{float(by_what['saving']):.3f} ms"),
        "start_ms": (float(by_what["starting"]), f"{float(by_what['starting']):.3f} ms"),
    }

    rows = {}
    for key, _, unit in LABELS:
        val, note = measured[key]
        rows[key] = {"value": val, "unit": unit, "budget": B[key], "met": val <= B[key], "note": note}
    return {
        "platform": "blood-playdate",
        "evidence": "Unicorn Cortex-M7 @ 168 MHz, 2 cy/instr; STM1 art manifest; clang .su call graph",
        "rows": rows,
        "hardware_phase22": load_hardware_phase22(ROOT / "perf/console-phase22.tsv"),
        "met": sum(1 for r in rows.values() if r["met"]),
        "total": len(rows),
    }


def collect_wasm(wasm_data: dict, B: dict) -> dict:
    rt = wasm_data["runtime"]
    st = wasm_data["static"]
    hp = wasm_data["heap"]
    pic = wasm_data["pictures"]
    fr = wasm_data["frame"]
    runs = hp["runs"]
    crossed = pic["crossed"]
    most = {k: max(int(own), int(runs[k]["is"])) for k, own in (
        ("journey_live_max", hp["journey_live_max"]), ("core_heap_peak", hp["core_heap_peak"]),
        ("step_asks", hp["step_asks"]["most"]), ("step_bytes", hp["step_bytes"]["most"]))}
    core_val = max(most["core_heap_peak"], int(rt["core_linear_bytes"]))

    measured = {
        "frame_ms": (float(fr["most"]), f"{fr['median']:.2f} med / {fr['most']:.2f} worst ms ({fr['frames']} frames)"),
        "turn_ms": (float(rt["turn_ms"]["most"]), f"{rt['turn_ms']['median']:.4f} med / {rt['turn_ms']['most']:.4f} worst ms"),
        "stack": (int(rt["stack"]["deepest"]), f"{rt['stack']['deepest']:,} B (load; step {rt['stack']['step_max']:,} B)"),
        "one_stack": (int(st["one_stack"]), f"{st['one_stack']:,} B (fn {st['max_frame_fn']})"),
        "journey": (most["journey_live_max"], f"{hp['journey_live_max']:,} B max live, {most['journey_live_max']:,} in {runs['games']} runs"),
        "core": (core_val, f"{core_val:,} B linear ({most['core_heap_peak']:,} B heap peak)"),
        "pictures": (max(int(pic["total_bytes"]), int(crossed["total_bytes"])), f"{pic['total_bytes']:,} B grown, {crossed['total_bytes']:,} over 12 maps"),
        "step_asks": (most["step_asks"], f"{hp['step_asks']['median']} med / {hp['step_asks']['most']} worst, {most['step_asks']} in {runs['games']} runs"),
        "step_bytes": (most["step_bytes"], f"{hp['step_bytes']['median']:,} med / {hp['step_bytes']['most']:,} worst, {most['step_bytes']:,} in {runs['games']} runs"),
        "save_ms": (float(rt["save_ms"]), f"{rt['save_ms']:.4f} ms (cold {rt['save_cold_ms']:.3f})"),
        "start_ms": (float(rt["start_ms"]), f"{rt['start_ms']:.4f} ms (cold {rt['start_cold_ms']:.3f})"),
    }

    rows = {}
    for key, _, unit in LABELS:
        val, note = measured[key]
        rows[key] = {"value": val, "unit": unit, "budget": B[key], "met": val <= B[key], "note": note}
    return {
        "platform": "blood-wasm",
        "evidence": f"Node {wasm_data['node']} Wasm runtime + wrapped malloc probe + headless Chrome moving turn frames",
        "rebuilt_matches": wasm_data.get("rebuilt_matches"),
        "rows": rows,
        "met": sum(1 for r in rows.values() if r["met"]),
        "total": len(rows),
    }


def fmt_limit(key: str, val: int, unit: str) -> str:
    return f"{val:,} {unit}".strip()


def print_table(B: dict, pd: dict, wm: dict):
    print(f"{'Budget':<34} {'PLAYDATE.md':>12} | {'Blood Playdate':<42} | {'Blood WASM':<42}")
    print("-" * 139)
    for key, label, unit in LABELS:
        pr, wr = pd["rows"][key], wm["rows"][key]
        pm = "MET " if pr["met"] else "MISS"
        wm_s = "MET " if wr["met"] else "MISS"
        print(f"{label:<34} {fmt_limit(key, B[key], unit):>12} | {pm} {pr['note']:<37} | {wm_s} {wr['note']:<37}")
    print("-" * 139)
    print(f"Summary: Blood Playdate {pd['met']}/{pd['total']} MET  |  Blood WASM {wm['met']}/{wm['total']} MET")
    hw = pd.get("hardware_phase22")
    if hw:
        print(f"Separate hardware note ({hw['source']}, PDU1-Y011515 OS 3.1.2): {hw['min_ms']:.3f} min / {hw['median_ms']:.3f} med / {hw['most_ms']:.3f} worst ms over {hw['frames']} journey frames")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", type=Path)
    ap.add_argument("--strict", action="store_true", help="fail on any MISS, including known misses")
    ap.add_argument("--run-gates", action="store_true", help="run blood/gate.sh and blood/playdate/gate.sh first")
    ap.add_argument("--budgets", type=Path, default=ROOT / "perf/budgets.json")
    ap.add_argument("--playdate-dir", type=Path, default=ROOT / "target/blood")
    ap.add_argument("--wasm-json", type=Path)
    ap.add_argument("--no-rebuild", action="store_true")
    args = ap.parse_args()

    table = json.loads(args.budgets.read_text(encoding="utf-8"))
    B = table["budgets"]
    md_budgets = parse_playdate_md(ROOT / "PLAYDATE.md")
    if B != md_budgets:
        diffs = {k: (B.get(k), md_budgets.get(k)) for k in sorted(set(B) | set(md_budgets)) if B.get(k) != md_budgets.get(k)}
        sys.exit(f"FAIL: {args.budgets} does not match PLAYDATE.md: {diffs}")

    needed = [
        args.playdate_dir / "gate/budgets.json",
        args.playdate_dir / "gate/frames-shell.txt",
        args.playdate_dir / "playdate/verify.json",
        args.playdate_dir / "playdate/art/manifest.json",
    ]
    if args.run_gates or not all(p.is_file() for p in needed):
        if args.playdate_dir != ROOT / "target/blood":
            missing = [str(p) for p in needed if not p.is_file()]
            sys.exit(f"FAIL: missing Playdate artifacts in {args.playdate_dir}: {missing}")
        subprocess.run(["sh", str(ROOT / "blood/gate.sh")], check=True)
        subprocess.run(["sh", str(ROOT / "blood/playdate/gate.sh")], check=True)

    pd = collect_playdate(args.playdate_dir, B)

    if args.wasm_json:
        wasm_data = json.loads(args.wasm_json.read_text(encoding="utf-8"))
    else:
        cmd = ["node", str(ROOT / "blood/browser/budgets.mjs")]
        if args.no_rebuild:
            cmd.append("--no-rebuild")
        out = subprocess.check_output(cmd, text=True)
        wasm_data = json.loads(out)
    wm = collect_wasm(wasm_data, B)

    print_table(B, pd, wm)

    unexpected = []
    known = []
    for plat_name, plat_data in (("playdate", pd), ("wasm", wm)):
        for key, row in plat_data["rows"].items():
            if not row["met"]:
                recorded = KNOWN_MISSES[plat_name].get(key)
                if recorded is not None and row["value"] <= recorded:
                    known.append(f"{plat_name}.{key}: {row['note']} (budget {B[key]})")
                elif recorded is not None:
                    unexpected.append(f"{plat_name}.{key}: {row['note']} is worse than the {recorded} on record (budget {B[key]})")
                else:
                    unexpected.append(f"{plat_name}.{key}: {row['note']} (budget {B[key]})")

    report = {
        "source": "PLAYDATE.md",
        "budgets": B,
        "playdate": pd,
        "wasm": wm,
        "known_misses": known,
        "unexpected_misses": unexpected,
    }
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")

    if unexpected:
        sys.exit("FAIL: unexpected budget miss(es): " + "; ".join(unexpected))
    if args.strict and known:
        sys.exit("FAIL (--strict): known budget miss(es): " + "; ".join(known))


if __name__ == "__main__":
    main()
