#!/bin/bash
# Saves in the app itself, by touch, on both phones: bash ios/saves-app.sh [max|small]
#
# Plays, saves, goes on, leaves, and dies inside a save and inside a repair. After
# each part the app's own files are copied out of its container and held, byte for
# byte, to the same play in the Playdate cartridge and the web's Wasm. Simulator
# evidence: a process that dies keeps what the kernel has, so this shows nothing of
# flash or of power. Needs target/blood/play/host-interchange. Attempts are kept.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
app_id=com.rastreus.strata.sim
playdate="$root/target/blood/play/host-interchange"
assets="$root/target/blood/play/cartridge-assets"
test -x "$playdate" || sh blood/play/interchange.sh --build-only
mkdir -p target/ios/saves-app
run=$(mktemp -d "$root/target/ios/saves-app/$(git rev-parse --short HEAD).$(date +%H%M%S).XXXXXX")
echo "$run"
phones=(max small)
[[ $# == 0 ]] || phones=("$1")
first=$(sh ios/device.sh "${phones[0]}" 2>/dev/null)
xcodebuild -project ios/Strata.xcodeproj -scheme Saves -derivedDataPath "$run/DD" \
    -destination "platform=iOS Simulator,id=$first,arch=arm64" build-for-testing >"$run/build.log" 2>&1 || { tail -40 "$run/build.log"; exit 1; }
tests=$(ls "$run"/DD/Build/Products/*.xctestrun)
node ios/Saves/web.mjs make "$run/web"

function phone() (
    set -euo pipefail
    d="$run/$1"
    mkdir "$d"
    id=$(sh ios/device.sh "$1" 2>/dev/null)
    function part() { # test, directory for the files it leaves
        xcodebuild test-without-building -xctestrun "$tests" -destination "platform=iOS Simulator,id=$id,arch=arm64" \
            -parallel-testing-enabled NO -only-testing:"SaveTests/Saves/$1" -resultBundlePath "$d/$2.xcresult" >"$d/$2.log" 2>&1 \
            || { grep -E 'error:|FRAME|CUT' "$d/$2.log" | tail; exit 1; }
        grep -q 'Executed 1 test, with 0 failures' "$d/$2.log"
        xcrun xcresulttool export attachments --path "$d/$2.xcresult" --output-path "$d/$2-frames" >/dev/null
        copy "$2"
    }
    # Each part installs the app again, over its files, and that moves them.
    function disk() { echo "$(xcrun simctl get_app_container "$id" "$app_id" data)/Library/Application Support/Journey"; }
    function copy() { ditto "$(disk)" "$d/$1"; }
    function same() { cmp "$1" "$2"; echo "$phone: $3"; }
    function gone() { test ! -e "$1" || { echo "$phone: $1 should not be there"; exit 1; }; }
    function die() { # in a recovery, at launch
        xcrun simctl launch --console --terminate-running-process "$id" "$app_id" -replay -refuse -cut "$1" >"$d/die-$1.log" 2>&1 &
        local child=$!
        for _ in $(seq 50); do kill -0 $child 2>/dev/null || break; sleep 0.2; done
        if kill -0 $child 2>/dev/null; then kill $child; echo "$phone: outlived $1"; exit 1; fi
        wait $child || true
    }
    # The same play in the Playdate's cartridge, over a disk that will not rename over a file.
    function console() { "$playdate" "$assets" "$d/playdate" 0 "$1" >/dev/null; cp "$d/playdate/journey.json" "$d/playdate-$2.json"; }

    phone=$1
    mkdir "$d/playdate"
    console A,ADVANCE_TALK,U,R,U,SAVE saved
    console A,U,LEAVE left
    console A,D,SAVE prior
    console A,U,SAVE lost

    xcrun simctl install "$id" "$run/DD/Build/Products/Debug-iphonesimulator/Strata.app"
    part test1Save saved
    same "$d/saved/journey.json" "$d/playdate-saved.json" "saved in the app = Playdate"
    same "$d/saved/journey.json" "$run/web/saved.json" "saved in the app = web"
    part test2Leave left
    same "$d/left/journey.json" "$d/playdate-left.json" "left the app = Playdate"
    same "$d/left/journey.json" "$run/web/left.json" "left the app = web"
    part test3Cut cut
    grep '^CUT' "$d/cut.log"
    gone "$d/cut/journey.json"
    same "$d/cut/old.tmp" "$d/playdate-prior.json" "died between two renames, old.tmp = the last published"
    same "$d/cut/new.tmp" "$d/playdate-lost.json" "died between two renames, new.tmp = the one that was not"
    die S1; copy before-repair
    diff -r "$d/cut" "$d/before-repair"; echo "$phone: died before the repair, nothing moved"
    die S2; copy after-repair
    gone "$d/after-repair/old.tmp"
    same "$d/after-repair/journey.json" "$d/cut/old.tmp" "died after the repair, journey.json = the last published"
    same "$d/after-repair/new.tmp" "$d/cut/new.tmp" "died after the repair, new.tmp left alone"
    part test4Repaired repaired
    same "$d/repaired/journey.json" "$d/cut/old.tmp" "went on and saved again = the last published"
    gone "$d/repaired/new.tmp"; gone "$d/repaired/old.tmp"
    # A long journey from each of the others, opened in the app and saved again.
    for from in web playdate; do
        mkdir "$d/from-$from"
        cp "$run/web/late.json" "$d/from-$from/journey.json"
        [[ $from == web ]] || "$playdate" "$assets" "$d/from-$from" 0 A,U,D,SAVE >/dev/null
        xcrun simctl terminate "$id" "$app_id" 2>/dev/null || true
        cp "$d/from-$from/journey.json" "$(disk)/journey.json"
        part test4Repaired "back-$from"
        same "$d/back-$from/journey.json" "$d/from-$from/journey.json" "a late journey from the $from, opened and saved again"
    done
    if cmp -s "$d/from-web/journey.json" "$d/from-playdate/journey.json"; then echo "the late journeys are one"; exit 1; fi
    node ios/Saves/web.mjs open "$d"/{saved,left,repaired,back-web,back-playdate}/journey.json
    echo "$phone: every save opens on the web and is written back the same"
)
pids=()
for one in "${phones[@]}"; do phone "$one" >"$run/$one.log" 2>&1 & pids+=($!); done
failed=0
for pid in "${pids[@]}"; do wait "$pid" || failed=1; done
for one in "${phones[@]}"; do cat "$run/$one.log"; done
if [[ $failed != 0 ]]; then echo "phone saves in the app FAILED" >&2; exit 1; fi
echo "phone saves in the app passed: ${phones[*]}"
