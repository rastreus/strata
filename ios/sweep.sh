#!/bin/bash
# Keep a durable index even if the next xcodebuild never finishes.
set -euo pipefail
cd "$(dirname "$0")/.."
base="target/ios/$(git rev-parse --short HEAD)/sweeps"
mkdir -p "$base"
run=$(mktemp -d "$base/$(date +%Y%m%d-%H%M%S).XXXXXX")
echo "$run"
git rev-parse HEAD >"$run/revision"
git status --short >"$run/tree"
for lane in max small; do
    for phase in check saves-app parity; do
        echo "bash ios/$phase.sh $lane"
    done
done >"$run/plan"
record() { echo "$(date -u +%FT%TZ) $*" | tee -a "$run/status"; }
while read -r shell script lane; do
    name="$(basename "$script" .sh)-$lane"
    record "$name started"
    "$shell" "$script" "$lane" </dev/null >"$run/$name.log" 2>&1 || {
        rc=$?
        record "$name failed $rc"
        exit "$rc"
    }
    record "$name passed"
done <"$run/plan"
record complete
