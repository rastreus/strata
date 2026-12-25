#!/bin/sh
# The whole journey by the buttons, in the code the console gets, in the emulator of its processor:
#   sh blood/play/arm.sh
# Build first with `sh blood/play/build.sh rehearsal device`.
set -eu
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
out="$ROOT/target/blood/play"
cpu="-mcpu=cortex-m7 -mthumb -mfloat-abi=hard -mfpu=fpv5-sp-d16"
mkdir -p "$out/arm"
[ -x "$ROOT/target/unicorn/bin/python" ] || { python3 -m venv "$ROOT/target/unicorn" && "$ROOT/target/unicorn/bin/pip" install -q unicorn==2.1.4 >&2; }
# shellcheck disable=SC2086
arm-none-eabi-gcc $cpu -O2 -ffreestanding -fno-builtin -fno-tree-loop-distribute-patterns -c "$ROOT/blood/turns/heap.c" -o "$out/arm/heap.o"
# shellcheck disable=SC2086
"$ROOT/blood/playdate-spike/arm-gcc.sh" $cpu -O2 -ffreestanding -fno-builtin -c "$ROOT/blood/play/host.c" -o "$out/arm/host.o"
# shellcheck disable=SC2086
arm-none-eabi-gcc $cpu -nostdlib -T "$ROOT/blood/turns/turns.ld" -Wl,-e,arm_play,--undefined=arm_start,--gc-sections,--no-warn-rwx-segments,-z,noexecstack \
    "$out/arm/heap.o" "$out/arm/host.o" "$ROOT/blood/rehearsal/build/arm/"*.ll.o -lgcc -o "$out/arm/rehearsal.elf"
"$ROOT/target/unicorn/bin/python" "$ROOT/blood/play/arm.py" "$out/arm/rehearsal.elf" "$out/rehearsal-assets" "$out/arm-rehearsal.log"
node "$ROOT/blood/play/oracle.mjs" check "$out/arm-rehearsal.log" "$out/arm-rehearsal.json"
