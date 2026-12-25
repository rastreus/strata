#!/bin/sh
# Phase 22 gate: pixel-exact Blood country renderer & all-12-map streamed art vs frozen Rust Arm dump.
#   sh blood/playdate/gate.sh
set -eu
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"
export PATH="$HOME/.blood/bin:$PATH:$HOME/.cargo/bin"

out="$ROOT/target/blood/playdate"
scenes="$out/scenes"
art="$out/art"
rust_dir="$out/rust-probe"
mkdir -p "$scenes" "$art" "$out/ir" "$out/arm"

# 1. Generate reference 213 poses from frozen web renderer (scenes.bin / scenes.json).
node perf/playdate/scenes.mjs web/strata.wasm tests/journey.json "$scenes"

# 2. Build frozen Rust Arm probe (thumbv7em-none-eabihf) and dump all 213 Rust Arm frames.
[ -x "$ROOT/target/unicorn/bin/python" ] || {
    python3 -m venv "$ROOT/target/unicorn"
    "$ROOT/target/unicorn/bin/pip" install -q unicorn==2.1.4 >&2
}
PY="$ROOT/target/unicorn/bin/python"
RUSTFLAGS="-Clink-arg=-T$ROOT/perf/playdate/probe.ld" \
    cargo build --manifest-path perf/playdate/Cargo.toml --locked --release --quiet \
    --target thumbv7em-none-eabihf --target-dir "$rust_dir"
rust_elf="$rust_dir/thumbv7em-none-eabihf/release/playdate-probe"
"$PY" blood/playdate/verify.py rust-dump "$rust_elf" "$scenes" "$out/rust-frames.bin" "$out/rust-hashes.json"

# 3. Generate all 12 per-map STM1 art tables (enforces <= 8 MB resident each) + poses.bin with Rust hashes.
node blood/playdate/art.mjs "$art" "$out/rust-hashes.json"

# 4. Law 11 check on shell and picture packages.
node blood/laws.mjs shell picture

# 5. Build Blood picture package for Cortex-M7 (-mno-outline for exact call-graph stack analysis).
sh blood/playdate-spike/fetch.sh "$ROOT/target/playdate-blood" >&2
rm -rf "$out/ir"/* "$out/arm"/*
(cd blood && BLOOD_CPU=-mno-simd128 blood build picprobe.main --target wasm32-unknown-unknown --emit ir -o "$out/ir" >&2)
for ll in "$out/ir"/*.ll; do
    awk -f "$ROOT/target/playdate-blood/playdate/tools/retarget.awk" "$ll" > "$out/arm/$(basename "$ll")"
done
ls "$out/arm"/*.ll | xargs -P 4 -I {} clang --target=thumbv7em-none-eabihf -mthumb \
    -mcpu=cortex-m7 -mfloat-abi=hard -mfpu=fpv5-sp-d16 -O2 -mno-movt -ffp-contract=off \
    -fno-builtin -mno-outline -ffunction-sections -fdata-sections -Wno-override-module -fstack-usage \
    -c {} -o {}.o

# Stack & recursion gate on pic_probe.main (all reachable fns <= 2,000 B, deepest chain <= 6 KB, 0 recursion).
node blood/frames.mjs "$out/arm" picprobe.main > "$out/frames-picture.json"
cat "$out/frames-picture.json"

# Link picture-probe.elf and run post-link guards (0 MOVW/MOVT, 0 .f64/d16..d31).
cpu="-mcpu=cortex-m7 -mthumb -mfloat-abi=hard -mfpu=fpv5-sp-d16"
arm-none-eabi-gcc $cpu -O2 -ffreestanding -fno-builtin -fno-tree-loop-distribute-patterns \
    -c blood/turns/heap.c -o "$out/heap.o"
arm-none-eabi-gcc $cpu -nostdlib -T blood/turns/turns.ld \
    -Wl,-e,pic_draw,--gc-sections,--no-warn-rwx-segments,-z,noexecstack \
    -Wl,--undefined=pic_canvas_size,--undefined=pic_frame_offset,--undefined=pic_land_draw \
    -Wl,--undefined=pic_pass_begin,--undefined=pic_pass_mix,--undefined=pic_pass_ground \
    -Wl,--undefined=pic_pass_blocks,--undefined=pic_pass_stands,--undefined=pic_pass_outline \
    -Wl,--undefined=pic_pass_develop,--undefined=pic_pass_figures \
    "$out/heap.o" "$out/arm"/*.o -lgcc -o "$out/picture-probe.elf"

if arm-none-eabi-readelf -r "$out/picture-probe.elf" | grep -qE 'R_ARM_THM_MOV[WT]'; then
    echo "error: MOVW/MOVT relocations remain in picture-probe.elf" >&2
    exit 1
fi
if arm-none-eabi-objdump -d "$out/picture-probe.elf" | awk -F'\t' 'NF>=3 && $3 ~ /^v/{print $3, $4}' | grep -qE '\.f64|\bd(1[6-9]|2[0-9]|3[01])\b'; then
    echo "error: double-precision or d16-d31 VFP instructions remain in picture-probe.elf" >&2
    exit 1
fi

# 6. Unicorn pixel-exact check: scenes.bin (Test A) + all 12 streamed STM1 maps (Test B).
"$PY" blood/playdate/verify.py verify "$out/picture-probe.elf" "$scenes" "$art" "$out/rust-frames.bin" "$out/verify.json"

# 7. Build StrataBlood.pdx device bundle with all post-link, stack, and recursion guards.
sh blood/playdate/build.sh device

echo "phase 22 picture gate is open"
