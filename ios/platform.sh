#!/bin/bash
# Local simulator only. Run after the sweep to exercise its late journey by Continue.
set -euo pipefail
cd "$(dirname "$0")/.."
. ios/lane.sh
function run_phone() (
    start_lane phase5 "$1" Platform
    record build
    xcodebuild "${args[@]}" -configuration Debug build -resultBundlePath "$d/build.xcresult" \
        >"$d/build.log" 2>&1 || { tail -40 "$d/build.log"; exit 1; }
    app="$d/DD/Build/Products/Debug-iphonesimulator/Platform.app"
    clip="$app/AppClips/StrataClip.app"
    widget="$app/PlugIns/Companion.appex"
    bundle=com.rastreus.strata.sim
    for path in "$clip/StrataClip" "$widget/Companion"; do
        xcrun vtool -show-build "$path" | grep 'platform IOSSIMULATOR'
    done
    test -d "$app/Metadata.appintents"
    test ! -d "$clip/Art/maps"
    test ! -d "$widget/Art"
    record clip
    xcrun simctl install "$id" "$clip"
    for card in 1 65; do
        SIMCTL_CHILD__XCAppClipURL="https://strata.example/creature/$card" \
            xcrun simctl launch --terminate-running-process "$id" "$bundle.Clip"
        sleep 2
        xcrun simctl io "$id" screenshot "$d/card-$card.png"
        xcrun simctl terminate "$id" "$bundle.Clip"
    done
    xcrun swift ios/clip-check.swift "$d" "$clip/Art"
    record platform
    xcrun simctl install "$id" "$app"
    home=$(xcrun simctl get_app_container "$id" "$bundle" data)/Documents
    function prove() {
        local label=$1
        shift
        if [[ -f "$home/platform-passed" ]]; then mv "$home/platform-passed" "$d/prior-$label"; fi
        xcrun simctl launch --terminate-running-process "$id" "$bundle" -replay -platform-proof "$@"
        for i in {1..100}; do
            if [[ -f "$home/platform-passed" ]]; then break; fi
            sleep 0.2
        done
        mv "$home/platform-passed" "$d/$label"
        cat "$d/$label"
        echo
    }
    if [[ ${VISIT:-1} == 1 ]]; then prove visit -visit; fi
    prove opening
    sleep 2
    xcrun simctl io "$id" screenshot "$d/bestiary.png"
    xcrun simctl terminate "$id" "$bundle"
    for size in 158 338 160; do
        for name in opening noon later; do
            cp "$home/$name-$size.png" "$d/"
        done
        if cmp -s "$d/noon-$size.png" "$d/later-$size.png"; then exit 1; fi
    done
)
phones "$@"
