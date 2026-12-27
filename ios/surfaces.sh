#!/bin/bash
# The widget and Spotlight where the system shows them: bash ios/surfaces.sh [max|small]
#
# Widgets outlive the app that brought them, so each run makes a simulator of its own
# and deletes it. Nothing on the phones of the other lanes is touched.
set -euo pipefail
cd "$(dirname "$0")/.."
. ios/lane.sh
function run_phone() (
    kind=iPhone-18-Pro-Max
    [[ $1 == max ]] || kind=iPhone-17
    own=$(xcrun simctl create "Strata surfaces $1 $$" "com.apple.CoreSimulator.SimDeviceType.$kind" \
        com.apple.CoreSimulator.SimRuntime.iOS-27-3)
    trap 'xcrun simctl delete "$own"' EXIT
    trap 'exit 130' INT
    trap 'exit 143' TERM
    xcrun simctl boot "$own"
    (
        start_lane surfaces "$1" Platform
        id=$own
        to="platform=iOS Simulator,id=$id,arch=arm64"
        record "own simulator $id"
        xcodebuild -project ios/Strata.xcodeproj -scheme Platform -derivedDataPath "$d/DD" -destination "$to" \
            build-for-testing -resultBundlePath "$d/build.xcresult" >"$d/build.log" 2>&1 || { tail -40 "$d/build.log"; exit 1; }
        xcrun simctl bootstatus "$id" -b
        node ios/Saves/web.mjs make "$d/web"
        xcrun simctl install "$id" "$d/DD/Build/Products/Debug-iphonesimulator/Platform.app"
        journey="$(xcrun simctl get_app_container "$id" com.rastreus.strata.sim data)/Library/Application Support/Journey"
        mkdir -p "$journey"
        cp "$d/web/late.json" "$journey/journey.json"
        record test
        xcodebuild test-without-building -xctestrun "$d"/DD/Build/Products/*.xctestrun -destination "$to" \
            -parallel-testing-enabled NO -resultBundlePath "$d/test.xcresult" >"$d/test.log" 2>&1 \
            || { grep -E 'error:|INK' "$d/test.log" | tail; exit 1; }
        grep -E '^INK' "$d/test.log"
        grep -q 'Executed 3 tests, with 0 failures' "$d/test.log"
        xcrun xcresulttool export attachments --path "$d/test.xcresult" --output-path "$d/frames"
        group=$(xcrun simctl get_app_container "$id" com.rastreus.strata.sim groups | awk '{print $2}')
        cp "$group/world-v1.json" "$d/"
        python3 - "$d/world-v1.json" <<'PY'
import json, sys
world = json.load(open(sys.argv[1]))
names = [card["name"] for card in world["discovered"]]
assert "Mola Strata" in names and "Nidus Lonsdaleite" not in names
assert world["companion"]["name"] in names and world["hour"] == world["arrivalHour"] == "Day 11 · Evening"
print(f"{len(names)} met, {world['companion']['name']} for company, {world['hour']}")
PY
    )
)
phones "$@"
