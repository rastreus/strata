#!/bin/sh
# From any directory. Requires dotnet and the normal check-saves.sh prerequisites.
set -eu
cd "$(dirname "$0")/../../.."
trap 'echo "Save recovery FAILED" >&2' EXIT
export DOTNET_ROLL_FORWARD=LatestMajor
export PATH="$HOME/.blood/bin:$PATH"
version=4.11.0
case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) platform=arm64-macos-13
        digest=c90c75e7d5db9c6ccbb7127840dfe43f0ac938b039a7ebed146d8ead383a572f ;;
    Darwin-x86_64) platform=x64-macos-13
        digest=5fc0de946c5b2fad33f16bd22a5b06f4fd0dfa7f6d770284237e3f1f3ca9f73d ;;
    Linux-x86_64) platform=x64-ubuntu-22.04
        digest=a46a9ff7cdd720f7955854c78e95df13f4cfe6b80691b05f8654fe19e8267179 ;;
    *) echo "No pinned Dafny archive for this platform" >&2; exit 1 ;;
esac
cache="${XDG_CACHE_HOME:-$HOME/.cache}/strata/dafny-$version-$platform"
dll="$cache/dafny/Dafny.dll"
if [ ! -f "$dll" ]; then
    mkdir -p "$cache"
    archive="$cache/release.zip"
    curl -fsSL --retry 3 -o "$archive" \
        "https://github.com/dafny-lang/dafny/releases/download/v$version/dafny-$version-$platform.zip"
    printf '%s  %s\n' "$digest" "$archive" | shasum -a 256 -c -
    unzip -qo "$archive" -d "$cache"
fi
build=$(dotnet "$dll" --version)
[ "${build%%+*}" = "$version" ]
echo "Dafny $build"
dotnet "$dll" verify docs/spdd/2026-12-26/SaveRecovery.dfy
sh blood/play/check-saves.sh
trap - EXIT
echo "Save recovery PASSED"
