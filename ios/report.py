"""Judge one Release simulator trace independently of every console budget."""
import csv
import json
import math
import runpy
import sys
from pathlib import Path

stats_ms = runpy.run_path(str(Path(__file__).resolve().parents[1] / "blood/playdate/profile.py"))["stats_ms"]
limit_us = 16670
root = Path(sys.argv[1])
with (root / "trace.tsv").open() as source:
    rows = [{key: int(value) for key, value in row.items()} for row in csv.DictReader(source, delimiter="\t")]

keys = [2,0,0,0,0, 1,0,0,0,0, 8,4,16,16] * 4
if [(r["run"], r["tick"], r["key"]) for r in rows] != [
        (run, tick, key) for run in range(6) for tick, key in enumerate(keys)]:
    sys.exit("incomplete or unexpected replay")
warm = [r["changed"] for r in rows[:len(keys)]]
if any(flag not in (0, 1) or (key and not flag) for key, flag in zip(keys, warm)):
    sys.exit("missing changed frame")
report = dict(model="iOS 27.3 simulator", p95_limit_us=limit_us,
              cold_ms=round(float((root / "cold-ms").read_text()), 2),
              peak_bytes=int((root / "peak-bytes").read_text()), runs=[])
failed = False
for run in range(1, 6):
    trace = [r for r in rows if r["run"] == run]
    if [r["changed"] for r in trace] != warm:
        sys.exit(f"run {run} changed different frames")
    samples = sorted(r["us"] for r in trace if r["changed"])
    if samples[0] <= 0:
        sys.exit("invalid timing")
    stats = stats_ms(samples)
    p95 = samples[math.ceil(len(samples) * .95) - 1]
    failed |= p95 > limit_us
    report["runs"].append(dict(run=run, frames=len(samples), p50_ms=stats["median_ms"],
                               p95_ms=p95 / 1000, max_ms=stats["worst_ms"],
                               missed=sum(r["missed"] for r in trace)))
text = json.dumps(report, indent=2)
(root / "summary.json").write_text(text + "\n")
print(text)
if failed:
    sys.exit("simulator p95 over 16.67 ms")
