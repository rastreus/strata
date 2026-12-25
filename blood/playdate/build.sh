#!/bin/sh
# Build StrataBlood.pdx (Phase 22 Playdate Blood country renderer & all-map profiler).
# Run from the repository root: sh blood/playdate/build.sh [all|sim|device]
set -eu
mode=${1:-device}
case "$mode" in all|sim|device) ;; *) echo "usage: build.sh [all|sim|device]" >&2; exit 2 ;; esac
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
SDK=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}
export PATH="$HOME/.blood/bin:$PATH:$HOME/.cargo/bin"

out="$ROOT/target/blood/playdate"
assets="$out/assets"
art="$out/art"
mkdir -p "$assets" "$art"

# Ensure pinned playdate-blood checkout exists.
sh "$ROOT/blood/playdate-spike/fetch.sh" "$ROOT/target/playdate-blood" >&2

# Ensure all-12-map STM1 art tables and poses.bin exist (with Rust hashes if present).
if [ ! -f "$art/poses.bin" ] || [ ! -f "$art/sweep.bin" ] || [ ! -f "$art/maps/quiet_rim.bin" ]; then
    if [ -f "$out/rust-hashes.json" ]; then
        node "$ROOT/blood/playdate/art.mjs" "$art" "$out/rust-hashes.json"
    else
        node "$ROOT/blood/playdate/art.mjs" "$art"
    fi
fi

# Populate PD_ASSETS with font + maps/*.bin + poses.bin + sweep.bin. Without gate.sh the last two
# may have no hashes in them, and then the console says that it checked nothing.
rm -rf "$assets"
mkdir -p "$assets/maps"
cp "$SDK"/Resources/Fonts/Roobert/Roobert-10-Bold.fnt "$SDK"/Resources/Fonts/Roobert/Roobert-10-Bold-table-*.png "$assets/"
cp "$art/maps/"*.bin "$assets/maps/"
cp "$art/poses.bin" "$art/sweep.bin" "$assets/"

# Keep Law 11 clean across shell, picture, and Playdate shell.
node "$ROOT/blood/laws.mjs" shell picture playdate/src

PD_LIB="$ROOT/target/playdate-blood/playdate"
cd "$ROOT/blood/playdate"
PLAYDATE_SDK_PATH="$SDK" \
  ARM_GCC="$ROOT/blood/playdate-spike/arm-gcc.sh" \
  PD_ASSETS="$assets" \
  PD_OUT="$out/StrataBlood.pdx" \
  "$PD_LIB/build.sh" "$mode"

if [ "$mode" != sim ]; then
  elf="$ROOT/blood/playdate/build/stage/pdex.elf"
  pdx="$out/StrataBlood.pdx"
  sh "$ROOT/blood/playdate/guard.sh" "$elf"
  # Every frame compiled for the cartridge itself <= 2,000 B, reached or not, but strata_pd.main,
  # which never runs.
  bad=$(cat "$ROOT/blood/playdate/build/arm/"*.su | awk -F'\t' '$2 > 2000 {
      name = $1; sub(/^.*:/, "", name); sub(/[$][0-9a-f]*$/, "", name)
      own = "blood$strata_pd_"; if (index(name, own) == 1) name = substr(name, length(own) + 1)
      if (name != "strata_pd.main") print name " " $2
  }')
  [ -z "$bad" ] || { echo "error: stack frame(s) over 2,000 B:" >&2; echo "$bad" >&2; exit 1; }
  # Built again with -mno-outline, so that every call can be followed.
  rm -rf "$out/arm-frames" && mkdir -p "$out/arm-frames"
  for ll in "$ROOT/blood/playdate/build/arm/"*.ll; do
    cp "$ll" "$out/arm-frames/$(basename "$ll")"
  done
  ls "$out/arm-frames/"*.ll | xargs -P 4 -I {} clang --target=thumbv7em-none-eabihf -mthumb \
    -mcpu=cortex-m7 -mfloat-abi=hard -mfpu=fpv5-sp-d16 -O2 -mno-movt -ffp-contract=off \
    -fno-builtin -mno-outline -ffunction-sections -fdata-sections -Wno-override-module -fstack-usage \
    -c {} -o {}.o
  # The core's own limits, but for the depth: the whole cartridge has the console's stack of about
  # 10,000 bytes, and not the core's share of it. The entry never runs there.
  node "$ROOT/blood/frames.mjs" "$out/arm-frames" pd.main --deepest=10000 > "$out/frames-cartridge.json"
  cat "$out/frames-cartridge.json"
  echo "=== StrataBlood.pdx ==="
  ls -la "$pdx"
  wc -c "$pdx/pdex.bin"
fi
