#!/bin/sh
# Rebuild both shells even when an old host is present.
set -eu
cd "$(dirname "$0")/../.."
sh blood/play/build.sh cartridge sim
sh blood/play/interchange.sh --build-only
sh playdate/fixtures/post-move/build.sh
node playdate/fixtures/post-move/check.mjs
