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
    sub.add_parser("eject").set_defaults(func=cmd_eject)

    args = p.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
