# Source inside a per-phone subshell with errexit. Keep the original exit
# status even if CoreSimulator or an unfinished bundle cannot be read.
record() { echo "$(date -u +%FT%TZ) $*" | tee -a "$d/status"; }

finish_lane() {
    local rc=$?
    trap - EXIT INT TERM HUP
    set +e
    if (( rc )); then
        record "failed $rc"
        if [[ -n ${id:-} ]]; then
            xcrun simctl io "$id" screenshot "$d/interrupted.png"
        fi
        for bundle in "$d"/*.xcresult; do
            [[ -d $bundle && $bundle != */build.xcresult ]] || continue
            xcrun xcresulttool export attachments --path "$bundle" --output-path "${bundle%.xcresult}-salvage"
        done
    else
        record passed
    fi
    exit "$rc"
}

start_lane() {
    lane=$2
    case "$lane" in max|small) ;; *) echo "expected max or small" >&2; exit 2 ;; esac
    export PATH="$HOME/.blood/bin:$PATH"
    local base="$PWD/target/ios/$(git rev-parse --short HEAD)/$1/$lane"
    mkdir -p "$base"
    d=$(mktemp -d "$base/$(date +%Y%m%d-%H%M%S).XXXXXX")
    echo "$d"
    exec > >(tee "$d/run.log") 2>&1
    trap finish_lane EXIT
    trap 'exit 130' INT
    trap 'exit 143' TERM
    trap 'exit 129' HUP
    record "started bash $0 $lane"
    git rev-parse HEAD
    git status --short
    git diff HEAD -- ios blood/play/art.mjs >"$d/changes.patch"
    xcodebuild -version | grep 'Xcode 27.3'
    blood --version
    node --version
    test "$(xcrun --sdk iphonesimulator --show-sdk-version)" = 27.3
    test "$(uname -m)" = arm64
    xcrun simctl list devices available -j >"$d/devices.json"
    id=$(sh ios/device.sh "$lane")
    record "destination $id"
    args=(-project ios/Strata.xcodeproj -scheme "$3" -derivedDataPath "$d/DD"
          -destination "platform=iOS Simulator,id=$id,arch=arm64" -parallel-testing-enabled NO)
    set -x
}

phones() {
    if (( $# == 0 )); then
        run_phone max
        run_phone small
    elif (( $# == 1 )); then
        run_phone "$1"
    else
        exit 2
    fi
}
