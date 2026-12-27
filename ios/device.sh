#!/bin/sh
# Boots one of the two phones of the lanes and says its id: sh ios/device.sh max|small
set -eu
case "$1" in
    max) model="iPhone 18 Pro Max" ;;
    small) model="iPhone 17" ;;
    *) echo "usage: sh ios/device.sh max|small" >&2; exit 2 ;;
esac
id=$(xcrun simctl list devices available -j | python3 -c '
import json, sys
devices = json.load(sys.stdin)["devices"]["com.apple.CoreSimulator.SimRuntime.iOS-27-3"]
[udid] = [x["udid"] for x in devices if x["name"] == sys.argv[1]]
print(udid)' "$model")
xcrun simctl bootstatus "$id" -b >&2
echo "$id"
