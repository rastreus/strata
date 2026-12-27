#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
. ios/lane.sh
function run_phone() (
    start_lane phase4 "$1" Strata
    record references
    sh blood/play/check-steps.sh
    record build
    bundle=com.rastreus.strata.probe
    xcodebuild "${args[@]}" -configuration Release build -resultBundlePath "$d/build.xcresult" \
        PRODUCT_BUNDLE_IDENTIFIER="$bundle" 'OTHER_SWIFT_FLAGS=$(inherited) -DSTRATA_PROBE -Xcc -DSTRATA_PROBE' \
        'OTHER_CFLAGS=$(inherited) -DSTRATA_PROBE' >"$d/build.log" 2>&1 || { tail -40 "$d/build.log"; exit 1; }
    app="$d/DD/Build/Products/Release-iphonesimulator/Strata.app"
    test "$(xcrun lipo -archs "$app/Strata")" = arm64
    xcrun vtool -show-build "$app/Strata" | grep 'platform IOSSIMULATOR'
    xcrun simctl install "$id" "$app"
    record replay
    node playdate/fixtures/post-move/check.mjs "$id" "$bundle" "$d"
    record portrait
    xcrun swift ios/portrait.swift "$d"
    record profile
    python3 ios/report.py "$d"
)
phones "$@"
