#!/bin/bash
# Clean, independent simulator builds. Preserve failed attempts as well.
set -euo pipefail
cd "$(dirname "$0")/.."
. ios/lane.sh
function run_phone() (
    start_lane phase1 "$1" Strata
    cp ios/Tests/Touch.swift "$d/"
    record build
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
    record touch
    xcodebuild "${args[@]}" test-without-building -resultBundlePath "$d/test.xcresult" | tee "$d/test.log"
    grep -q 'Executed 1 test, with 0 failures' "$d/test.log"
    record attachments
    export_frames
    xcrun swift ios/frames.swift "$d/frames"
)
phones "$@"
