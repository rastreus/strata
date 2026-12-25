#!/usr/bin/env python3
"""The Blood shell on a real Playdate over USB.

    python3 blood/play/console.py rehearse   # plays the whole journey there, and takes its log off
    python3 blood/play/console.py play       # only the middle part: runs one that is there already
    python3 blood/play/console.py fetch      # only the last part, after a run that broke off
    python3 blood/play/console.py install    # leaves Games/StrataPlay.pdx there, for playing

Build first with `sh blood/play/build.sh rehearsal device` and `sh blood/play/build.sh cartridge
device`. The console has to be unlocked, and so has the Mac, or it does not mount the console's disk.
A rehearsal puts Games/StrataRehearsal.pdx and Data/com.rastreus.strata.rehearsal there and takes both
away again. It never touches Strata.pdx, StrataPlay.pdx or the saves of either, and says so with a sum
of Strata.pdx and its save from before and after.
"""
import hashlib
import os
import select
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "playdate"), str(ROOT / "blood/playdate")]
from device import PDUTIL, capture_screen, find_device, open_serial, send_cmd  # noqa: E402
from profile import Disk, copy_bytes, crash_bytes  # noqa: E402

OUT = ROOT / "target/blood/play"
REHEARSAL, PLAY = "StrataRehearsal.pdx", "StrataPlay.pdx"
DATA = "com.rastreus.strata.rehearsal"
LOG = OUT / "console-rehearsal.log"


def sums(mount: Path):
    """Phase 15's cartridge and its save, which are not ours to change."""
    out = {}
    for top in (mount / "Games/Strata.pdx", mount / "Data/com.rastreus.strata"):
        for path in sorted(top.rglob("*")) if top.is_dir() else []:
            if path.is_file() and not path.name.startswith("._"):
                out[str(path.relative_to(mount))] = hashlib.sha256(path.read_bytes()).hexdigest()
    return out


def remove(mount: Path, *names):
    for name in names:
        path = mount / name
        for one in (path, path.with_name("._" + path.name)):
            if one.is_dir():
                shutil.rmtree(one, onerror=lambda f, p, info: None if issubclass(info[0], FileNotFoundError) else sys.exit(str(info[1])))
            else:
                one.unlink(missing_ok=True)
        if path.exists():
            sys.exit(f"still on the console: {path}")


def put(mount: Path, name: str):
    src, dst = OUT / name, mount / "Games" / name
    if not (src / "pdex.bin").is_file():
        sys.exit(f"there is no device build in {src}")
    remove(mount, f"Games/{name}")
    for one in [src, *sorted(src.rglob("*"))]:
        to = dst / one.relative_to(src)
        if one.name == "pdex.dylib" or one.name.startswith("._"):
            continue  # the Simulator's
        if one.is_dir():
            to.mkdir()
        else:
            copy_bytes(one, to)
    for path in dst.rglob("._*"):
        path.unlink(missing_ok=True)


def listen(dev: str, seconds: float):
    fd, lines, buf = open_serial(dev), [], bytearray()
    deadline = time.monotonic() + seconds
    try:
        while time.monotonic() < deadline:
            if not select.select([fd], [], [], 0.25)[0]:
                continue
            try:
                buf.extend(os.read(fd, 16384))
            except (BlockingIOError, InterruptedError):
                continue
            *whole, rest = bytes(buf).split(b"\n")
            buf = bytearray(rest)
            for raw in whole:
                said = raw.decode("utf-8", errors="replace").rstrip("\r")
                if "[P23] " not in said:
                    continue
                said = said.split("[P23] ", 1)[1]
                lines.append(said)
                if said.startswith(("save told=1 ", "round", "STUCK", "end")) or said.startswith("sum") and "00 sum" in said:
                    print(f"{time.strftime('%H:%M:%S')} {said}", flush=True)
                if said.startswith("end"):
                    return lines, None
                if said.startswith("STUCK"):
                    return lines, said
        return lines, f"no end in {seconds:.0f} s"
    finally:
        os.close(fd)


def finish(before=None, crash=None):
    with Disk() as disk:
        log = disk / "Data" / DATA / "rehearsal.log"
        copy_bytes(log, LOG)
        after = sums(disk)
        crashed = crash_bytes(disk)
        remove(disk, f"Games/{REHEARSAL}", f"Data/{DATA}")
    if before is not None and after != before:
        sys.exit("FAIL: Strata.pdx or its save is not as it was")
    if crash is not None and crashed != crash:
        sys.exit(f"FAIL: crashlog.txt went from {crash} to {crashed} bytes")
    print(f"wrote {LOG}; {len(after)} files of Strata.pdx and its save {'as they were' if before is not None else 'there'}")
    subprocess.run(["node", str(ROOT / "blood/play/oracle.mjs"), "check", str(LOG), str(OUT / "console-rehearsal.json")], check=True)


def play():
    """Runs the rehearsal that is on the console and hears it out over USB, with no disk in it."""
    dev = find_device()
    subprocess.run([str(PDUTIL), dev, "run", f"/Games/{REHEARSAL}"], check=True)
    said, wrong = listen(dev, 1800.0)
    heard = OUT / "console-serial.log"
    heard.write_text("\n".join(said) + "\n")
    fd = open_serial(dev)
    try:
        (OUT / "console-stats.txt").write_bytes(send_cmd(fd, "stats"))
        capture_screen(fd, OUT / "console-end.png")
    finally:
        os.close(fd)
    if wrong:
        print(f"FAIL: {wrong}")
    else:
        subprocess.run(["node", str(ROOT / "blood/play/oracle.mjs"), "check", str(heard), str(OUT / "console-serial.json")], check=True)
    return wrong


def rehearse():
    with Disk() as disk:
        before, crash = sums(disk), crash_bytes(disk)
        put(disk, REHEARSAL)
        remove(disk, f"Data/{DATA}")
    wrong = play()
    finish(before, crash)
    if wrong:
        sys.exit(1)


def install():
    with Disk() as disk:
        before = sums(disk)
        put(disk, PLAY)
        after = sums(disk)
        games = sorted(p.name for p in (disk / "Games").iterdir() if "trata" in p.name and not p.name.startswith("._"))
        bin_sum = hashlib.sha256((disk / "Games" / PLAY / "pdex.bin").read_bytes()).hexdigest()
    if after != before or not before:
        sys.exit("FAIL: Strata.pdx or its save is not as it was")
    print(f"{PLAY} pdex.bin {bin_sum}\non the console: {', '.join(games)}; {len(after)} files of Strata.pdx and its save as they were")


if __name__ == "__main__":
    todo = {"rehearse": rehearse, "play": lambda: sys.exit(1 if play() else 0), "fetch": finish, "install": install}.get(sys.argv[1] if len(sys.argv) == 2 else "")
    if todo is None:
        sys.exit(__doc__)
    todo()
