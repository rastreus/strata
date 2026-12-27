#!/bin/sh
# Builds the Mac host and Cortex-M7 Arm interchange runners over the real Blood
# Playdate cartridge (`blood/cartridge`) and verifies byte-identical saves across
# Act I, Act II, Act III, and Victory / ContinueAfterVictory in Unicorn with
# Playdate OS 3.1.2 non-overwriting rename semantics.
#
#   sh blood/play/interchange.sh [--build-only] [--corrupt]
set -eu
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"
export PATH="$HOME/.blood/bin:$PATH:$HOME/.cargo/bin"

out="$ROOT/target/blood/play"
mkdir -p "$out"

if [ ! -f "$ROOT/blood/cartridge/build/sim/libgame.a" ] || [ ! -f "$out/cartridge-assets/Strata-10.fnt" ]; then
    sh "$ROOT/blood/play/build.sh" cartridge sim
fi
clang -O1 -Wall "$ROOT/blood/play/interchange.c" "$ROOT/blood/cartridge/build/sim/libgame.a" -o "$out/host-interchange"

if [ "${1:-}" = "--build-only" ]; then
    exit 0
fi

mkdir -p "$out/arm"
if [ ! -f "$ROOT/blood/cartridge/build/arm/$(ls "$ROOT/blood/cartridge/build/arm" 2>/dev/null | grep '\.ll\.o$' | head -n 1 || echo missing)" ]; then
    sh "$ROOT/blood/play/build.sh" cartridge device
fi

cpu="-mcpu=cortex-m7 -mthumb -mfloat-abi=hard -mfpu=fpv5-sp-d16"
[ -x "$ROOT/target/unicorn/bin/python" ] || { python3 -m venv "$ROOT/target/unicorn" && "$ROOT/target/unicorn/bin/pip" install -q unicorn==2.1.4 >&2; }
# shellcheck disable=SC2086
arm-none-eabi-gcc $cpu -O2 -ffreestanding -fno-builtin -fno-tree-loop-distribute-patterns \
    -c "$ROOT/blood/turns/heap.c" -o "$out/arm/heap.o"
# shellcheck disable=SC2086
"$ROOT/blood/playdate-spike/arm-gcc.sh" $cpu -O2 -ffreestanding -fno-builtin \
    -c "$ROOT/blood/play/interchange.c" -o "$out/arm/interchange.o"
# shellcheck disable=SC2086
arm-none-eabi-gcc $cpu -nostdlib -T "$ROOT/blood/turns/turns.ld" \
    -Wl,-e,ic_run,--gc-sections,--no-warn-rwx-segments,-z,noexecstack \
    "$out/arm/heap.o" "$out/arm/interchange.o" "$ROOT/blood/cartridge/build/arm/"*.ll.o -lgcc \
    -o "$out/arm/interchange.elf"

"$ROOT/target/unicorn/bin/python" "$ROOT/blood/play/arm_interchange.py" \
    "$out/arm/interchange.elf" "$out/cartridge-assets" "$@"
