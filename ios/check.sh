#!/bin/bash
# Clean, independent simulator builds. Preserve failed attempts as well.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.blood/bin:$PATH"
function run_phone() (
    set -euo pipefail
    lane=$1
    case $lane in
        max) model="iPhone 18 Pro Max" ;;
        small) model="iPhone 17" ;;
        *) echo "usage: bash ios/check.sh [max|small]" >&2; exit 2 ;;
    esac
    base="$PWD/target/ios/$(git rev-parse --short HEAD)/phase1/$lane"
    mkdir -p "$base"
    d=$(mktemp -d "$base/$(date +%Y%m%d-%H%M%S).XXXXXX")
    echo "$d"
    exec > >(tee "$d/run.log") 2>&1
    git status --short
    git diff HEAD -- ios blood/play/art.mjs >"$d/changes.patch"
    cp ios/Tests/Touch.swift "$d/"
    xcodebuild -version | grep 'Xcode 27.3'
    blood --version
    node --version
    test "$(xcrun --sdk iphonesimulator --show-sdk-version)" = 27.3
    xcrun simctl list devices available -j >"$d/devices.json"
    id=$(python3 - "$d/devices.json" "$model" <<'PY'
import json,sys
devices = json.load(open(sys.argv[1]))['devices']['com.apple.CoreSimulator.SimRuntime.iOS-27-3']
[udid] = [x['udid'] for x in devices if x['name'] == sys.argv[2]]
print(udid)
PY
)
    echo "$model $id"
    xcrun simctl bootstatus "$id" -b
    test "$(uname -m)" = arm64
    args=(-project ios/Strata.xcodeproj -scheme Strata -derivedDataPath "$d/DD"
          -destination "platform=iOS Simulator,id=$id,arch=arm64" -parallel-testing-enabled NO)
    xcodebuild "${args[@]}" build-for-testing -resultBundlePath "$d/build.xcresult" >"$d/build.log" 2>&1 || { tail -40 "$d/build.log"; exit 1; }
    app="$d/DD/Build/Products/Debug-iphonesimulator/Strata.app"
    for bin in "$app/Strata" "$app/Strata.debug.dylib"; do
        test "$(xcrun lipo -archs "$bin")" = arm64
        xcrun vtool -show-build "$bin" | tee "$d/$(basename "$bin").platform"
        grep -q 'platform IOSSIMULATOR' "$d/$(basename "$bin").platform"
    done
    xcrun nm -u "$app/Strata.debug.dylib" >"$d/imports"
    if grep -E '_(sigaction|signal|phone_.*|pdb_.*)$' "$d/imports"; then exit 1; fi
    test "$(plutil -extract UISupportedInterfaceOrientations json -o - "$app/Info.plist")" = '["UIInterfaceOrientationPortrait"]'
    function export_frames() {
        if test -d "$d/test.xcresult"; then
            xcrun xcresulttool export attachments --path "$d/test.xcresult" --output-path "$d/frames"
        fi
    }
    trap export_frames EXIT
    xcodebuild "${args[@]}" test-without-building -resultBundlePath "$d/test.xcresult" | tee "$d/test.log"
    grep -q 'Executed 1 test, with 0 failures' "$d/test.log"
    trap - EXIT
    export_frames
    xcrun swift ios/frames.swift "$d/frames"
)
if [[ $# == 0 ]]; then
    run_phone max
    run_phone small
else
    run_phone "$1"
fi
