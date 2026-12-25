#!/bin/sh
set -eu
export PATH="$HOME/.blood/bin:$PATH:$HOME/.cargo/bin"
out=$1
mkdir -p "$out"
out=$(cd "$out" && pwd)
cd "$(dirname "$0")/.."
node laws.mjs browser
# The Blood cache cannot see the linker input abi.o. Build in a fresh workspace
# with only the two local packages, so web builds also need no console SDK.
work=$(mktemp -d "$out/build.XXXXXX")
trap 'rm -rf "$work"' EXIT
cp -R browser core "$work/"
cd "$work"
echo 'Workspace { members: ["browser", "core"] }' > workspace.blood
host=$(rustc -vV | sed -n 's/^host: //p')
export WEB_LD=${BLOOD_WASM_LD:-$(command -v wasm-ld || echo "$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld/wasm-ld")}
export WEB_ABI="$work/abi.o"
clang --target=wasm32-unknown-unknown -Oz -c browser/abi.c -o "$WEB_ABI"
BLOOD_WASM_LD="$PWD/browser/link.sh" blood build browser --target wasm32-unknown-unknown --release --opt z --emit cdylib -o "$out/strata.wasm"
