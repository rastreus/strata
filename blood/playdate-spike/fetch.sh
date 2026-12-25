#!/bin/sh
# Clone kubukoz/playdate-blood (Apache License 2.0) at the pinned commit.
set -eu
PIN=f46b99d8e744077fa4fadec8e605097d991db24d
dest=${1:-target/playdate-blood}
if [ ! -d "$dest/.git" ]; then
  mkdir -p "$(dirname "$dest")"
  git clone https://github.com/kubukoz/playdate-blood.git "$dest"
fi
git -C "$dest" checkout --detach "$PIN"
actual=$(git -C "$dest" rev-parse HEAD)
if [ "$actual" != "$PIN" ]; then
  echo "error: expected $PIN, got $actual" >&2
  exit 1
fi
echo "playdate-blood pinned at $actual"
