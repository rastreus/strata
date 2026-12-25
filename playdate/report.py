"""Read the Simulator callback's timings and compare every frame with the web."""
import json
from pathlib import Path
from statistics import median

root = Path("target/playdate/bench")
scenes = json.loads((root / "scenes.json").read_text())["scenes"]
data = (root / "scenes.bin").read_bytes()
frames = (root / "frames.bin").read_bytes()
times = [int(t) / 1e6 for t in (root / "ns.txt").read_text().splitlines()]
size = 52 * 240
assert len(frames) == len(times) * size == len(scenes) * size
errors = []
for i, s in enumerate(scenes):
    want = data[s["want"]:s["want"] + size]
    got = frames[i * size:(i + 1) * size]
    errors.append((int.from_bytes(want, "big") ^ int.from_bytes(got, "big")).bit_count())
print("Pixels different from web, median and max", median(errors), max(errors))
for pose in ["all", "at rest", "in a step", "in a turn"]:
    ts = [t for t, s in zip(times, scenes) if pose == "all" or s["pose"] == pose]
    print(pose, len(ts), "median and max ms", median(ts), max(ts))
