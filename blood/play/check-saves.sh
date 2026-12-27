#!/bin/sh
# Exercise all three save implementations and the browser from this checkout.
set -eu
cd "$(dirname "$0")/../.."
unset STRATA_ROOT INTERCHANGE_HOST INTERCHANGE_IOS
sh playdate/build.sh save
target/playdate/save_test --recovery
cargo build --locked --release -p strata-cli
sh blood/browser/build.sh target/blood/save-browser
cmp target/blood/save-browser/strata.wasm web/strata.wasm
echo "Browser Wasm matches this build"
sh blood/play/check-steps.sh
out=target/blood/play
clang -O1 -Wall -DCARTRIDGE blood/play/host.c blood/cartridge/build/sim/libgame.a -o "$out/host-recovery"
"$out/host-recovery" "$out/cartridge-assets" --recovery
# The phone's own disk, in the simulator and on the Mac. This also leaves the
# host that the interchange cases below need.
bash ios/saves.sh

# The general Node suite permits missing tools. Here every interchange case must run.
node --input-type=module <<'JS'
import { run } from 'node:test';
import { spec } from 'node:test/reporters';
const tests = run({ files: ['tests/interchange.test.js'] });
process.exitCode = 1;
tests.on('test:summary', ({ file, success, counts }) => {
  if (!file && success && counts.tests > 0 && counts.passed === counts.tests) process.exitCode = 0;
});
tests.compose(spec).pipe(process.stdout);
JS
