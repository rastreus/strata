"""The console's processor, in an emulator that counts: what turns.py and budgets.py share.

It wants unicorn 2.1.4, which gate.sh puts in target/unicorn. As in perf/playdate.py, instructions
are counted exactly and time is judged at two cycles to each.
"""
import ctypes
import re
import struct
import subprocess
import sys
from pathlib import Path

from unicorn import Uc, UcError, UC_ARCH_ARM, UC_HOOK_BLOCK, UC_MODE_MCLASS, UC_MODE_THUMB
from unicorn.unicorn_py3.unicorn import uclib
from unicorn.arm_const import (UC_ARM_REG_LR, UC_ARM_REG_PC, UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3,
                               UC_ARM_REG_SP, UC_CPU_ARM_CORTEX_M7)

CLOCK, PACE = 168e6, 2
BASE, STACK, ROOM, STOP = 0x60000000, 0x20000000, 0x70000000, 0x10000000
STACK_ROOM, BUFFER = 1 << 16, 1 << 20
END, SAME = 6, 0xFFFFFFFF
COUNT = Path(__file__).resolve().parents[2] / "perf/playdate/count.c"


def ms(instructions):
    return round(instructions * PACE / CLOCK * 1000, 3)


def spread(values):
    values = sorted(values)
    return dict(median=values[len(values) // 2], p99=values[int(len(values) * 0.99)], most=values[-1]) if values else None


class Elf:
    def __init__(self, raw):
        head = struct.unpack_from("<16sHHIIIIIHHHHHH", raw)
        rows = [struct.unpack_from("<10I", raw, head[6] + i * head[11]) for i in range(head[12])]
        # What is loaded, and how far it reaches with what is only set aside.
        self.image = [(r[3], raw[r[4]:r[4] + r[5]]) for r in rows if r[2] & 2 and r[1] != 8]
        self.end = max(r[3] + r[5] for r in rows if r[2] & 2)
        self.symbols = {}
        table = next(r for r in rows if r[1] == 2)
        strings = rows[table[6]][4]
        for at in range(table[4], table[4] + table[5], 16):
            name, value = struct.unpack_from("<II", raw, at)
            text = raw[strings + name:raw.index(b"\0", strings + name)].decode()
            self.symbols[re.sub(r"\$[0-9a-f]{32}$", "", text)] = value

    def of(self, name):
        found = [v for n, v in self.symbols.items() if n == name or n.endswith("_" + name)]
        assert len(found) == 1, f"{len(found)} functions called {name}"
        return found[0]


class Machine:
    """The processor with a build in it. What it runs is counted, and what it asks of the heap."""

    def __init__(self, elf, work):
        self.elf, self.uc = elf, Uc(UC_ARCH_ARM, UC_MODE_THUMB | UC_MODE_MCLASS)
        uc = self.uc
        uc.ctl_set_cpu_model(UC_CPU_ARM_CORTEX_M7)
        uc.mem_map(BASE, (elf.end - BASE + 0xFFFF) & ~0xFFFF)
        uc.mem_map(STACK, STACK_ROOM)
        uc.mem_map(STOP, 0x1000)
        uc.mem_map(ROOM, 2 * BUFFER)
        image = bytearray(max(at + len(b) for at, b in elf.image) - BASE)
        for at, data in elf.image:
            image[at - BASE:at - BASE + len(data)] = data
            uc.mem_write(at, data)
        library = Path(work) / "count.so"
        subprocess.run(["cc", "-O2", "-shared", "-fPIC", "-o", library, COUNT], check=True)
        count = ctypes.CDLL(str(library))
        self.kept = (ctypes.create_string_buffer(bytes(image), len(image)), (ctypes.c_uint16 * (len(image) // 2 + 1))())
        count.count_from(self.kept[0], ctypes.c_uint32(BASE), ctypes.c_uint32(len(image)), self.kept[1])
        self.counted = ctypes.c_uint64.in_dll(count, "counted")
        hook = ctypes.c_size_t()
        assert uclib.uc_hook_add(uc._uch, ctypes.byref(hook), ctypes.c_int(UC_HOOK_BLOCK), ctypes.cast(count.count_block, ctypes.c_void_p),
                                 None, ctypes.c_uint64(1), ctypes.c_uint64(0)) == 0

    def now(self):
        return (self.counted.value, *struct.unpack("<4I", self.uc.mem_read(self.elf.of("heap_count"), 16)))

    def run(self, name, *values):
        """Calls a function and gives back what it left in its first register."""
        uc = self.uc
        for reg, value in zip((UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3), values):
            uc.reg_write(reg, value)
        uc.reg_write(UC_ARM_REG_SP, STACK + STACK_ROOM)
        uc.reg_write(UC_ARM_REG_LR, STOP | 1)
        try:
            uc.emu_start(self.elf.of(name) | 1, STOP)
        except UcError as error:
            sys.exit(f"stopped at {uc.reg_read(UC_ARM_REG_PC):#x}: {error}")
        return uc.reg_read(UC_ARM_REG_R0)
