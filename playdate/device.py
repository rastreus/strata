#!/usr/bin/env python3
"""Host-side helper for communicating with a Playdate over USB serial.

Uses only the Python 3 standard library. No pyserial required.
"""
import argparse
import glob
import hashlib
import os
import select
import struct
import subprocess
import sys
import termios
import time
import zlib
from pathlib import Path

SDK = Path(os.environ.get("PLAYDATE_SDK_PATH", Path.home() / "Developer/PlaydateSDK"))
PDUTIL = SDK / "bin/pdutil"
MOUNT = Path("/Volumes/PLAYDATE")
WIDTH, HEIGHT = 400, 240
SCREEN_BYTES = WIDTH * HEIGHT // 8  # 12,000 bytes (50 bytes/row, MSB-first)


def find_device():
    matches = sorted(glob.glob("/dev/cu.usbmodemPDU1_*"))
    if not matches:
        raise RuntimeError("No Playdate USB serial device found (/dev/cu.usbmodemPDU1_*)")
    return matches[0]


def open_serial(dev=None):
    dev = dev or find_device()
    fd = os.open(dev, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
    attrs = termios.tcgetattr(fd)
    attrs[0] = 0
    attrs[1] = 0
    attrs[2] = termios.CS8 | termios.CREAD | termios.CLOCAL
    attrs[3] = 0
    attrs[4] = termios.B115200
    attrs[5] = termios.B115200
    termios.tcsetattr(fd, termios.TCSANOW, attrs)
    # Drain any stale bytes
    while True:
        r, _, _ = select.select([fd], [], [], 0.02)
        if not r:
            break
        try:
            if not os.read(fd, 4096):
                break
        except BlockingIOError:
            break
    return fd


def send_cmd(fd, text, wait=0.4, idle=0.15):
    os.write(fd, (text + "\n").encode("utf-8"))
    start = time.monotonic()
    last = start
    out = bytearray()
    while True:
        now = time.monotonic()
        if now - start >= wait and (now - last >= idle or now - start >= wait + 2.0):
            break
        r, _, _ = select.select([fd], [], [], 0.05)
        if r:
            try:
                chunk = os.read(fd, 16384)
                if chunk:
                    out.extend(chunk)
                    last = time.monotonic()
            except BlockingIOError:
                pass
    return bytes(out)


def write_gray_png(path, width, height, pixels_bytes):
    def chunk(tag, data):
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    raw = bytearray()
    for y in range(height):
        raw.append(0)
        raw.extend(pixels_bytes[y * width : (y + 1) * width])
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 0, 0, 0, 0)
    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
        + chunk(b"IEND", b"")
    )
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def capture_screen(fd, out_png, raw_bin=None, timeout=4.0):
    os.write(fd, b"screen\n")
    marker = b"~screen:\n"
    buf = bytearray()
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        r, _, _ = select.select([fd], [], [], 0.05)
        if r:
            try:
                chunk = os.read(fd, 16384)
                if chunk:
                    buf.extend(chunk)
            except BlockingIOError:
                pass
        idx = buf.find(marker)
        if idx >= 0 and len(buf) >= idx + len(marker) + SCREEN_BYTES:
            bits = bytes(buf[idx + len(marker) : idx + len(marker) + SCREEN_BYTES])
            if raw_bin:
                p = Path(raw_bin)
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_bytes(bits)
            gray = bytearray(WIDTH * HEIGHT)
            ink = 0
            for i, byte in enumerate(bits):
                base = i * 8
                for b in range(8):
                    if byte & (0x80 >> b):
                        gray[base + b] = 255
                    else:
                        gray[base + b] = 0
                        ink += 1
            write_gray_png(out_png, WIDTH, HEIGHT, gray)
            digest = hashlib.sha256(bits).hexdigest()
            return ink, digest
    raise RuntimeError(f"Timed out waiting for screen dump (got {len(buf)} bytes)")


def cmd_find(_args):
    print(find_device())


def cmd_info(_args):
    fd = open_serial()
    try:
        for c in ("version", "serialread", "batpct", "stats"):
            out = send_cmd(fd, c, wait=0.4)
            print(f"=== {c} ===")
            print(out.decode("utf-8", errors="replace").strip())
    finally:
        os.close(fd)


def cmd_raw(args):
    fd = open_serial()
    try:
        out = send_cmd(fd, args.command, wait=args.wait)
        print(out.decode("utf-8", errors="replace"), end="")
    finally:
        os.close(fd)


def cmd_screen(args):
    fd = open_serial()
    try:
        ink, digest = capture_screen(fd, args.output, args.raw)
        print(f"saved {args.output} ({ink} ink px, sha256={digest})")
    finally:
        os.close(fd)


def cmd_datadisk(_args):
    dev = find_device()
    subprocess.run([str(PDUTIL), dev, "datadisk"], check=True)
    deadline = time.monotonic() + 25.0
    while time.monotonic() < deadline:
        if MOUNT.is_dir() and (MOUNT / "Games").exists():
            print(f"mounted {MOUNT}")
            return
        time.sleep(0.5)
    raise RuntimeError(f"Timed out waiting for {MOUNT} to mount")


def read_until_marker(fd, marker, timeout=30.0):
    buf = bytearray()
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        r, _, _ = select.select([fd], [], [], 0.1)
        if r:
            try:
                chunk = os.read(fd, 16384)
                if chunk:
                    buf.extend(chunk)
                    if marker in buf:
                        # Drain brief trailing bytes
                        end = time.monotonic() + 0.15
                        while time.monotonic() < end:
                            r2, _, _ = select.select([fd], [], [], 0.05)
                            if not r2:
                                break
                            try:
                                extra = os.read(fd, 16384)
                                if extra:
                                    buf.extend(extra)
                            except BlockingIOError:
                                break
                        return buf.decode("utf-8", errors="replace")
            except BlockingIOError:
                pass
    raise RuntimeError(
        f"Timed out waiting for {marker!r} (got {len(buf)} bytes):\n"
        + buf[-1000:].decode("utf-8", errors="replace")
    )


def parse_kv(line):
    d = {}
    for tok in line.split():
        if "=" in tok:
            k, v = tok.split("=", 1)
            try:
                d[k] = int(v)
            except ValueError:
                d[k] = v
    return d


def summarize_ms(values_us):
    if not values_us:
        return None
    s = sorted(v / 1000.0 for v in values_us)
    n = len(s)
    mid = n // 2
    med = s[mid] if n % 2 else (s[mid - 1] + s[mid]) / 2.0
    p99_idx = min(n - 1, int(round(0.99 * (n - 1))))
    return {
        "count": n,
        "min_ms": round(s[0], 3),
        "median_ms": round(med, 3),
        "p99_ms": round(s[p99_idx], 3),
        "worst_ms": round(s[-1], 3),
        "over_20ms": sum(1 for v in s if v > 20.0),
    }


def parse_os_stats(text):
    out = {}
    for line in text.splitlines():
        line = line.strip()
        for key in ("mem alloced:", "mem reserved:", "mem total:", "frame count:", "frame time:", "disp time:"):
            if line.startswith(key):
                val = line.split(":", 1)[1].strip()
                try:
                    out[key[:-1]] = int(val)
                except ValueError:
                    try:
                        out[key[:-1]] = float(val)
                    except ValueError:
                        out[key[:-1]] = val
    return out


def cmd_measure(args):
    import json

    out_dir = Path(args.outdir)
    out_dir.mkdir(parents=True, exist_ok=True)
    fd = open_serial()
    log_parts = []
    try:
        # 1. Boot info & OS stats
        os.write(fd, b"msg boot\n")
        boot_raw = read_until_marker(fd, b"[M] mem ", timeout=10.0)
        log_parts.append("=== BOOT ===\n" + boot_raw)
        stats_boot_raw = send_cmd(fd, "stats", wait=0.4)
        stats_boot = parse_os_stats(stats_boot_raw.decode("utf-8", errors="replace"))
        log_parts.append("=== STATS BOOT ===\n" + stats_boot_raw.decode("utf-8", errors="replace"))

        # 2. Opening script (77 frames + manual save S)
        os.write(fd, b"msg script\n")
        script_raw = read_until_marker(fd, b"[M] script_done", timeout=60.0)
        log_parts.append("=== SCRIPT ===\n" + script_raw)
        stats_post_raw = send_cmd(fd, "stats", wait=0.4)
        stats_post = parse_os_stats(stats_post_raw.decode("utf-8", errors="replace"))
        log_parts.append("=== STATS POST-OPENING ===\n" + stats_post_raw.decode("utf-8", errors="replace"))

        # 3. Moving-frame & benchmark sweep (~99 Doorstep frames)
        os.write(fd, b"msg sweep\n")
        sweep_raw = read_until_marker(fd, b"[M] sweep_done", timeout=60.0)
        log_parts.append("=== SWEEP ===\n" + sweep_raw)
        stats_end_raw = send_cmd(fd, "stats", wait=0.4)
        stats_end = parse_os_stats(stats_end_raw.decode("utf-8", errors="replace"))
        log_parts.append("=== STATS END ===\n" + stats_end_raw.decode("utf-8", errors="replace"))
    finally:
        os.close(fd)

    (out_dir / "measure.log").write_text("\n".join(log_parts), encoding="utf-8")

    # Parse [M] lines
    boot_info = {}
    mem_post_script = {}
    mem_post_sweep = {}
    script_frames, script_passes = [], []
    sweep_frames, sweep_passes = [], []

    for line in boot_raw.splitlines():
        if "[M] boot " in line:
            boot_info = parse_kv(line.split("[M] boot ", 1)[1])

    for line in script_raw.splitlines():
        if "[M] frame " in line:
            script_frames.append(parse_kv(line.split("[M] frame ", 1)[1]))
        elif "[M] pass " in line:
            script_passes.append(parse_kv(line.split("[M] pass ", 1)[1]))
        elif "[M] mem " in line:
            mem_post_script = parse_kv(line.split("[M] mem ", 1)[1])

    for line in sweep_raw.splitlines():
        if "[M] frame " in line:
            sweep_frames.append(parse_kv(line.split("[M] frame ", 1)[1]))
        elif "[M] pass " in line:
            sweep_passes.append(parse_kv(line.split("[M] pass ", 1)[1]))
        elif "[M] mem " in line:
            mem_post_sweep = parse_kv(line.split("[M] mem ", 1)[1])

    country_opening = [f for f in script_frames if f.get("tag") == "country"]
    turns_opening = [f for f in script_frames if f.get("turn", 0) > 0]
    bench_door = [f for f in sweep_frames if str(f.get("tag", "")).startswith("bench_")]
    moving_sweep = [f for f in sweep_frames if str(f.get("tag", "")).startswith("sweep_")]

    passes_summary = {}
    for key in ("prep",):
        passes_summary[key] = summarize_ms([f[key] for f in sweep_frames])
    for key in ("mix", "ground", "blocks", "stands", "outline", "develop", "figures", "present"):
        passes_summary[key] = summarize_ms([p[key] for p in sweep_passes])

    summary = {
        "boot": boot_info,
        "os_stats_boot": stats_boot,
        "mem_post_opening": mem_post_script,
        "os_stats_post_opening": stats_post,
        "mem_post_sweep": mem_post_sweep,
        "os_stats_post_sweep": stats_end,
        "opening_country": {
            "render": summarize_ms([f["render"] for f in country_opening]),
            "draw": summarize_ms([f["draw"] for f in country_opening]),
            "update": summarize_ms([f["update"] for f in country_opening]),
        },
        "opening_turns": summarize_ms([f["turn"] for f in turns_opening]),
        "sweep_all": {
            "render": summarize_ms([f["render"] for f in sweep_frames]),
            "draw": summarize_ms([f["draw"] for f in sweep_frames]),
            "update": summarize_ms([f["update"] for f in sweep_frames]),
        },
        "sweep_moving": {
            "render": summarize_ms([f["render"] for f in moving_sweep]),
            "draw": summarize_ms([f["draw"] for f in moving_sweep]),
            "update": summarize_ms([f["update"] for f in moving_sweep]),
        },
        "bench_door": [
            {
                "tag": f["tag"],
                "px": f["px"] / 10.0,
                "py": f["py"] / 10.0,
                "deg": f["deg"],
                "prep_ms": round(f["prep"] / 1000.0, 3),
                "render_ms": round(f["render"] / 1000.0, 3),
                "draw_ms": round(f["draw"] / 1000.0, 3),
            }
            for f in bench_door
        ],
        "sweep_passes": passes_summary,
    }
    (out_dir / "measure.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(summary, indent=2))


def press_btn(fd, name, hold=0.08, settle=0.25):
    os.write(fd, f"btn +{name}\n".encode("ascii"))
    time.sleep(hold)
    os.write(fd, f"btn -{name}\n".encode("ascii"))
    time.sleep(settle)
    # Drain echoed serial output
    while True:
        r, _, _ = select.select([fd], [], [], 0.01)
        if not r:
            break
        try:
            if not os.read(fd, 4096):
                break
        except BlockingIOError:
            break


def press_seq(fd, seq, settle=0.28):
    names = {"A": "a", "B": "b", "U": "up", "D": "down", "L": "left", "R": "right"}
    for ch in seq:
        press_btn(fd, names[ch], hold=0.08, settle=settle)


def cmd_play_opening(args):
    out_dir = Path(args.outdir)
    out_dir.mkdir(parents=True, exist_ok=True)
    fd = open_serial()
    try:
        shots = []

        def snap(fname):
            path = out_dir / fname
            ink, digest = capture_screen(fd, path)
            print(f"{fname}: {ink} ink px, sha256={digest[:16]}")
            shots.append((fname, ink, digest))

        snap("01-title.png")
        press_seq(fd, "A", settle=0.45)
        snap("02-crossing.png")
        press_seq(fd, "A" * 10, settle=0.35)
        snap("03-doorstep.png")
        press_seq(fd, "UUURUUUULU", settle=0.35)
        snap("04-walked.png")
        press_seq(fd, "A", settle=0.30)
        snap("05-dialogue.png")
        press_seq(fd, "AAA", settle=0.30)
        press_seq(fd, "UUUUU", settle=0.35)
        press_seq(fd, "AA", settle=0.35)
        snap("06-battle.png")
        press_seq(fd, "DDDDA", settle=0.25)
        press_seq(fd, "DDDDDA", settle=0.25)
        press_seq(fd, "DDDDA", settle=0.25)
        press_seq(fd, "DDDDDDA", settle=0.25)
        press_seq(fd, "A", settle=0.55)  # victory confirm -> auto-save overwrites journey.json
        snap("07-post-battle.png")
        press_seq(fd, "B", settle=0.30)
        snap("08-journal.png")
        press_seq(fd, "R", settle=0.30)
        snap("09-company.png")
        press_seq(fd, "R", settle=0.30)
        snap("10-bestiary.png")
        press_seq(fd, "B", settle=0.35)
        stats_raw = send_cmd(fd, "stats", wait=0.4)
        print("=== stats after opening ===")
        print(stats_raw.decode("utf-8", errors="replace").strip())
    finally:
        os.close(fd)


def cmd_verify_continue(args):
    out_dir = Path(args.outdir)
    out_dir.mkdir(parents=True, exist_ok=True)
    fd = open_serial()
    try:
        for fname in ("11-title-continue.png",):
            ink, digest = capture_screen(fd, out_dir / fname)
            print(f"{fname}: {ink} ink px, sha256={digest[:16]}")
        press_seq(fd, "A", settle=0.55)
        ink, digest = capture_screen(fd, out_dir / "12-resumed.png")
        print(f"12-resumed.png: {ink} ink px, sha256={digest[:16]}")
    finally:
        os.close(fd)


def cmd_eject(_args):
    subprocess.run(["sync"], check=True)
    diskutil = "/usr/sbin/diskutil" if Path("/usr/sbin/diskutil").exists() else "diskutil"
    subprocess.run([diskutil, "eject", str(MOUNT)], check=True)
    deadline = time.monotonic() + 25.0
    while time.monotonic() < deadline:
        matches = glob.glob("/dev/cu.usbmodemPDU1_*")
        if matches:
            time.sleep(3.0)
            print(f"re-enumerated {matches[0]}")
            return
        time.sleep(0.5)
    raise RuntimeError("Timed out waiting for Playdate serial device to re-enumerate")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(dest="action", required=True)

    sub.add_parser("find").set_defaults(func=cmd_find)
    sub.add_parser("info").set_defaults(func=cmd_info)

    pc = sub.add_parser("cmd")
    pc.add_argument("command")
    pc.add_argument("--wait", type=float, default=0.5)
    pc.set_defaults(func=cmd_raw)

    ps = sub.add_parser("screen")
    ps.add_argument("output")
    ps.add_argument("--raw")
    ps.set_defaults(func=cmd_screen)

    sub.add_parser("datadisk").set_defaults(func=cmd_datadisk)
    pm = sub.add_parser("measure")
    pm.add_argument("outdir")
    pm.set_defaults(func=cmd_measure)
    pp = sub.add_parser("play-opening")
    pp.add_argument("outdir")
    pp.set_defaults(func=cmd_play_opening)
    pv = sub.add_parser("verify-continue")
    pv.add_argument("outdir")
    pv.set_defaults(func=cmd_verify_continue)
    sub.add_parser("eject").set_defaults(func=cmd_eject)

    args = p.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
