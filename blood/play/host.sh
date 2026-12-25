#!/bin/sh
# The shell on the Mac with no console and no window: sh blood/play/host.sh [rehearsal|cartridge]...
# Build first with `sh blood/play/build.sh rehearsal sim` and `sh blood/play/build.sh cartridge sim`.
set -eu
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
SDK=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}
out="$ROOT/target/blood/play"
[ $# -gt 0 ] || set -- cartridge rehearsal
for which in "$@"; do
    case "$which" in
        rehearsal) flags="-include $ROOT/blood/rehearsal/heap.h -I$SDK/C_API -DTARGET_EXTENSION=1 -DTARGET_SIMULATOR=1" ;;
        cartridge) flags=-DCARTRIDGE ;;
        *) echo "usage: host.sh [rehearsal|cartridge]..." >&2; exit 2 ;;
    esac
    # shellcheck disable=SC2086
    clang -O1 -Wall $flags "$ROOT/blood/play/host.c" "$ROOT/blood/$which/build/sim/libgame.a" -o "$out/host-$which"
    if [ "$which" = rehearsal ]; then
        "$out/host-rehearsal" "$out/rehearsal-assets" "$out/host-rehearsal.log"
        node "$ROOT/blood/play/oracle.mjs" check "$out/host-rehearsal.log" "$out/host-rehearsal.json"
    else
        mkdir -p "$out/saves"
        node "$ROOT/blood/play/oracle.mjs" saves "$out/saves" 657 900 1300 2300 3100 4100
        "$out/host-cartridge" "$out/cartridge-assets" "$out/saves/"*.json
    fi
done
