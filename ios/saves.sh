#!/bin/bash
# The phone's saves without its screen: bash ios/saves.sh [--build-only]
#
# Builds ios/Saves/saves.c over the phone's own Blood, store and Storage.c, for the
# simulator and for the Mac, and runs the interruption histories of
# playdate/recovery.h on both. target/ios/saves/ios-host is left for
# tests/interchange.test.js, and runs the simulator's build in the simulator.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
assets="$root/target/blood/play/cartridge-assets"
test -f "$assets/Strata-10.fnt" || sh blood/play/build.sh cartridge sim
out="$root/target/ios/saves"
rm -rf "$out"
mkdir -p "$out"
sh ios/library.sh "$out" >"$out/library.log" 2>&1 || { tail -30 "$out/library.log"; exit 1; }
ir=$(ls -d "$out"/build.*/ir)
id=$(sh ios/device.sh small)

function build() (
    export SDKROOT=$(xcrun --sdk "$2" --show-sdk-path)
    mkdir "$out/$1"
    if [[ $1 == ios ]]; then
        cp "$out/libStrata.a" "$out/$1/"   # the very library the app links
    else
        ls "$ir"/*.ll | xargs -P 6 -I% sh -c 'xcrun clang -target "$1" -O1 -ffp-contract=off -Wno-override-module -c "$2" -o "$3/$(basename "$2").o"' - "$3" % "$out/$1"
        xcrun libtool -static -o "$out/$1/libStrata.a" "$out/$1"/*.o
    fi
    xcrun clang -target "$3" -O1 -Wall -Werror ios/Saves/saves.c "$out/$1/libStrata.a" -o "$out/$1/saves"
)
build ios iphonesimulator arm64-apple-ios27.3-simulator &
a=$!
build mac macosx "arm64-apple-macos$(sw_vers -productVersion | cut -d. -f1).0" &
wait $a
wait $!
xcrun vtool -show-build "$out/ios/saves" | grep -q 'platform IOSSIMULATOR'
printf '#!/bin/sh\nexec xcrun simctl spawn %s "%s" "$@"\n' "$id" "$out/ios/saves" >"$out/ios-host"
chmod +x "$out/ios-host"
[[ ${1:-} != --build-only ]] || exit 0

# Each has a disk of its own, so they go side by side.
pids=()
for how in refuse replace unread; do
    mkdir -p "$out/disk/ios-$how" "$out/disk/mac-$how"
    "$out/ios-host" "$assets" "$out/disk/ios-$how" --$how >"$out/ios-$how.log" 2>&1 & pids+=($!)
    "$out/mac/saves" "$assets" "$out/disk/mac-$how" --$how >"$out/mac-$how.log" 2>&1 & pids+=($!)
done
failed=0
for pid in "${pids[@]}"; do wait "$pid" || failed=1; done
cat "$out"/{ios,mac}-{refuse,replace,unread}.log
for on in ios mac; do
    grep -q 'refuse: controls=18 recovery-cuts=83 retry-cuts=140$' "$out/$on-refuse.log" || failed=1
    grep -q 'replace: controls=14 recovery-cuts=57 retry-cuts=72$' "$out/$on-replace.log" || failed=1
    grep -q 'refuse mirrors passed' "$out/$on-refuse.log" || failed=1
    grep -q 'replace mirrors passed' "$out/$on-replace.log" || failed=1
    grep -q 'unread journeys: left as they were' "$out/$on-unread.log" || failed=1
done
if [[ $failed != 0 ]]; then echo "phone saves FAILED" >&2; exit 1; fi
echo "phone saves: 384 histories on each of two targets, 768 in all"
