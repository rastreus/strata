#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")"
sh blood/browser/build.sh target/blood/browser
cp target/blood/browser/strata.wasm web/strata.wasm
ls -lh web/strata.wasm
