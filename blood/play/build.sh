#!/bin/sh
# Builds a cartridge that plays Strata: sh blood/play/build.sh [cartridge|rehearsal] [all|sim|device]
#
# `cartridge` is the game, as StrataPlay.pdx. `rehearsal` is the same shell played by itself.
# What comes out is in target/blood/play. A device build is held to the console's limits: guard.sh
# for what it cannot load, and frames.mjs for its stack.
set -eu
which=${1:-cartridge}
mode=${2:-all}
case "$which" in cartridge) name=StrataPlay ;; rehearsal) name=StrataRehearsal ;; *) echo "usage: build.sh [cartridge|rehearsal] [all|sim|device]" >&2; exit 2 ;; esac
case "$mode" in all|sim|device) ;; *) echo "usage: build.sh [cartridge|rehearsal] [all|sim|device]" >&2; exit 2 ;; esac
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
SDK=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}
export PATH="$HOME/.blood/bin:$PATH:$HOME/.cargo/bin"

out="$ROOT/target/blood/play"
maps="$ROOT/target/blood/playdate/art"
assets="$out/$which-assets"
mkdir -p "$out"

sh "$ROOT/blood/playdate-spike/fetch.sh" "$ROOT/target/playdate-blood" >&2
[ -f "$maps/maps/quiet_rim.bin" ] || node "$ROOT/blood/playdate/art.mjs" "$maps"

rm -rf "$assets"
mkdir -p "$assets/maps"
cp "$maps/maps/"*.bin "$assets/maps/"
node "$ROOT/blood/play/art.mjs" "$assets" "$SDK"
node "$ROOT/playdate/card.mjs" "$assets"
flags=
if [ "$which" = rehearsal ]; then
    node "$ROOT/blood/play/oracle.mjs" journey "$assets/journey.bin"
    flags="-include $ROOT/blood/rehearsal/heap.h"
fi

node "$ROOT/blood/laws.mjs" shell picture play
# The entries have the console's part and no more, and never name the game at all.
if grep -nE '(^|[^a-z_.])strata\.' "$ROOT/blood/cartridge/src/main.blood"; then
    echo "error: the cartridge's entry reaches past play" >&2
    exit 1
fi

cd "$ROOT/blood/$which"
PLAYDATE_SDK_PATH="$SDK" ARM_GCC="$ROOT/blood/playdate-spike/arm-gcc.sh" PD_ASSETS="$assets" PD_CFLAGS="$flags" \
    PD_OUT="$out/$name.pdx" "$ROOT/target/playdate-blood/playdate/build.sh" "$mode"

if [ "$mode" != sim ]; then
    sh "$ROOT/blood/playdate/guard.sh" build/stage/pdex.elf
    # The build as it ships lets clang share code between functions, which hides who calls whom.
    rm -rf "$out/$which-frames"
    mkdir -p "$out/$which-frames"
    cp build/arm/*.ll "$out/$which-frames/"
    ls "$out/$which-frames/"*.ll | xargs -P 8 -I {} clang --target=thumbv7em-none-eabihf -mthumb \
        -mcpu=cortex-m7 -mfloat-abi=hard -mfpu=fpv5-sp-d16 -O2 -mno-movt -ffp-contract=off \
        -fno-builtin -mno-outline -ffunction-sections -fdata-sections -Wno-override-module -fstack-usage \
        -c {} -o {}.o
    node "$ROOT/blood/frames.mjs" "$out/$which-frames" "$which.main" --deepest=10000 > "$out/$which-frames.json"
    cat "$out/$which-frames.json"
    wc -c "$out/$name.pdx/pdex.bin"
fi
