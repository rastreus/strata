#!/bin/bash
# Clean, independent simulator builds. Preserve failed attempts as well.
set -euo pipefail
cd "$(dirname "$0")/.."
. ios/lane.sh
# The two other shells the last test is held to. Built from source, so that neither is stale.
export PATH="$HOME/.blood/bin:$PATH:$HOME/.cargo/bin"
sh blood/play/build.sh cartridge sim >/dev/null
sh blood/play/interchange.sh --build-only
sh playdate/fixtures/post-move/build.sh >/dev/null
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
    # One hold is taken away by the system: another app comes to the front under the finger.
    touch "$d/test.log"
    (
        set +ex
        for _ in $(seq 600); do
            grep -q '^INTERRUPT' "$d/test.log" && break
            sleep 0.5
        done
        sleep 2
        xcrun simctl launch "$id" com.apple.Preferences
    ) &
    interruption=$!
    xcodebuild "${args[@]}" test-without-building -resultBundlePath "$d/test.xcresult" | tee "$d/test.log" || { kill $interruption 2>/dev/null; exit 1; }
    wait $interruption
    grep -q 'Executed 3 tests, with 0 failures' "$d/test.log"
    grep -E '^(LAYOUT|HEARD)' "$d/test.log" | tee "$d/presentation"
    # The last test ends with a save. The same steps without the looking and reading must leave the same.
    record trace
    cp "$(xcrun simctl get_app_container "$id" com.rastreus.strata.sim data)/Library/Application Support/Journey/journey.json" "$d/app.json"
    read -r _ steps buttons <<<"$(grep '^STEPS' "$d/test.log")"
    node ios/trace.mjs "$d" "$steps" "$buttons"
    record attachments
    export_frames
    xcrun swift ios/frames.swift "$d/frames" | tee -a "$d/presentation"
)
if (( $# )); then phones "$@"; exit; fi
# Side by side. Each has its own simulator, build and attempt.
run_phone max & max=$!
run_phone small & small=$!
rc=0
wait $max || rc=$?
wait $small || rc=$?
exit $rc
