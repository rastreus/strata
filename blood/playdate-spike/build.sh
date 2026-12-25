#!/bin/sh
# Build StrataSpike.pdx (Blood + playdate-blood shape proof).
# Run from the repository root: sh blood/playdate-spike/build.sh [all|sim|device]
set -eu
mode=${1:-all}
case "$mode" in all|sim|device) ;; *) echo "usage: build.sh [all|sim|device]" >&2; exit 2 ;; esac
ROOT=$(pwd)
SDK=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}
export PATH="$HOME/.blood/bin:$PATH"

sh blood/playdate-spike/fetch.sh "$ROOT/target/playdate-blood"
node blood/playdate-spike/fixture.mjs "$ROOT/blood/playdate-spike/Source" "$ROOT/target/playdate/spike-ref.bin"

PD_LIB="$ROOT/target/playdate-blood/playdate"
cd "$ROOT/blood/playdate-spike"
PLAYDATE_SDK_PATH="$SDK" ARM_GCC="$ROOT/blood/playdate-spike/arm-gcc.sh" \
  "$PD_LIB/build.sh" "$mode"

if [ "$mode" != sim ]; then
  elf="$ROOT/blood/playdate-spike/build/stage/pdex.elf"
  pdx="$ROOT/blood/playdate-spike/StrataSpike.pdx"
  if arm-none-eabi-readelf -r "$elf" | grep -qE 'R_ARM_THM_MOV[WT]'; then
    echo "error: MOVW/MOVT relocations remain in $elf" >&2
    exit 1
  fi
  if arm-none-eabi-objdump -d "$elf" | awk -F'\t' 'NF>=3 && $3 ~ /^v/{print $3, $4}' | grep -qE '\.f64|\bd(1[6-9]|2[0-9]|3[01])\b'; then
    echo "error: double-precision or d16-d31 VFP instructions remain in $elf" >&2
    exit 1
  fi
  echo "=== StrataSpike.pdx ==="
  ls -la "$pdx"
  wc -c "$pdx/pdex.bin"
  echo "=== Top .su stack frames ==="
  cat "$ROOT/blood/playdate-spike/build/arm/"*.su | sort -k2 -nr | head -n 12
fi
