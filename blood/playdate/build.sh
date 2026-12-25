#!/bin/sh
# Build StrataBlood.pdx (Phase 22 Playdate Blood country renderer & all-map profiler).
# Run from the repository root: sh blood/playdate/build.sh [all|sim|device]
set -eu
mode=${1:-device}
case "$mode" in all|sim|device) ;; *) echo "usage: build.sh [all|sim|device]" >&2; exit 2 ;; esac
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
SDK=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}
export PATH="$HOME/.blood/bin:$PATH:$HOME/.cargo/bin"

out="$ROOT/target/blood/playdate"
assets="$out/assets"
art="$out/art"
mkdir -p "$assets" "$art"

# Ensure pinned playdate-blood checkout exists.
sh "$ROOT/blood/playdate-spike/fetch.sh" "$ROOT/target/playdate-blood" >&2

# Ensure all-12-map STM1 art tables and poses.bin exist (with Rust hashes if present).
if [ ! -f "$art/poses.bin" ] || [ ! -f "$art/maps/quiet_rim.bin" ]; then
    if [ -f "$out/rust-hashes.json" ]; then
        node "$ROOT/blood/playdate/art.mjs" "$art" "$out/rust-hashes.json"
    else
        node "$ROOT/blood/playdate/art.mjs" "$art"
    fi
fi

# Populate PD_ASSETS with font + maps/*.bin + poses.bin.
rm -rf "$assets"
mkdir -p "$assets/maps"
cp "$SDK"/Resources/Fonts/Roobert/Roobert-10-Bold.fnt "$SDK"/Resources/Fonts/Roobert/Roobert-10-Bold-table-*.png "$assets/"
cp "$art/maps/"*.bin "$assets/maps/"
cp "$art/poses.bin" "$assets/"

# Keep Law 11 clean across shell, picture, and Playdate shell.
node "$ROOT/blood/laws.mjs" shell picture playdate/src

PD_LIB="$ROOT/target/playdate-blood/playdate"
cd "$ROOT/blood/playdate"
PLAYDATE_SDK_PATH="$SDK" \
  ARM_GCC="$ROOT/blood/playdate-spike/arm-gcc.sh" \
  PD_ASSETS="$assets" \
  PD_OUT="$out/StrataBlood.pdx" \
  "$PD_LIB/build.sh" "$mode"

if [ "$mode" != sim ]; then
  elf="$ROOT/blood/playdate/build/stage/pdex.elf"
  pdx="$out/StrataBlood.pdx"
  if arm-none-eabi-readelf -r "$elf" | grep -qE 'R_ARM_THM_MOV[WT]'; then
    echo "error: MOVW/MOVT relocations remain in $elf" >&2
    exit 1
  fi
  if arm-none-eabi-objdump -d "$elf" | awk -F'\t' 'NF>=3 && $3 ~ /^v/{print $3, $4}' | grep -qE '\.f64|\bd(1[6-9]|2[0-9]|3[01])\b'; then
    echo "error: double-precision or d16-d31 VFP instructions remain in $elf" >&2
    exit 1
  fi
  # Enforce every reachable .su stack frame <= 2,000 B (excluding strata_pd.main, which never runs).
  bad=$(cat "$ROOT/blood/playdate/build/arm/"*.su | awk -F'\t' '$2 > 2000 {
      name = $1; sub(/^.*:/, "", name); sub(/[$][0-9a-f]*$/, "", name)
      own = "blood$strata_pd_"; if (index(name, own) == 1) name = substr(name, length(own) + 1)
      if (name != "strata_pd.main") print name " " $2
  }')
  if [ -n "$bad" ]; then
    echo "error: stack frame(s) over 2,000 B:" >&2
    echo "$bad" >&2
    exit 1
  fi
  # Also build with -mno-outline into target/blood/playdate/arm-frames for exact call-graph + recursion check.
  rm -rf "$out/arm-frames" && mkdir -p "$out/arm-frames"
  for ll in "$ROOT/blood/playdate/build/arm/"*.ll; do
    cp "$ll" "$out/arm-frames/$(basename "$ll")"
  done
  ls "$out/arm-frames/"*.ll | xargs -P 4 -I {} clang --target=thumbv7em-none-eabihf -mthumb \
    -mcpu=cortex-m7 -mfloat-abi=hard -mfpu=fpv5-sp-d16 -O2 -mno-movt -ffp-contract=off \
    -fno-builtin -mno-outline -ffunction-sections -fdata-sections -Wno-override-module -fstack-usage \
    -c {} -o {}.o
  # Check per-function <= 2,000 B and 0 recursion (frames.mjs enforces 6 KB chain for core; we allow shell init/update <= 10 KB if needed).
  node -e '
    import("node:fs").then(fs => {
      import("node:path").then(path => {
        import("node:child_process").then(cp => {
          const dir = process.argv[1];
          const files = fs.readdirSync(dir);
          const frames = new Map();
          for (const f of files.filter(x => x.endsWith(".su"))) {
            for (const line of fs.readFileSync(path.join(dir, f), "utf8").trim().split("\n")) {
              if (!line) continue;
              const [where, bytes, kind] = line.split("\t");
              if (kind !== "static") throw new Error(where + " non-static stack");
              frames.set(where.slice(where.indexOf(":") + 1), Number(bytes));
            }
          }
          const plain = n => n.replace(/\$[0-9a-f]{32}/, "").replace(/^blood\$strata_pd_/, "").replace(/^blood\$(?:\w+_(?=\w+\.))?/, "");
          const wide = [...frames.entries()].filter(([n, b]) => plain(n) !== "strata_pd.main" && b > 2000);
          const top = [...frames.entries()].filter(([n]) => plain(n) !== "strata_pd.main").sort((a, b) => b[1] - a[1]).slice(0, 12);
          console.log("=== StrataBlood top .su frames (excl. main) ===");
          for (const [n, b] of top) console.log(`  ${b}\t${plain(n)}`);
          if (wide.length) {
            console.error("error: over 2000 B:", wide);
            process.exit(1);
          }
          // Call-graph recursion check over all .o files in dir (matching frames.mjs).
          const objects = files.filter(x => x.endsWith(".o")).map(x => path.join(dir, x));
          const code = cp.execFileSync("arm-none-eabi-objdump", ["-dr", "--no-show-raw-insn", ...objects], { encoding: "utf8", maxBuffer: 1 << 30 });
          const calls = new Map();
          let at = null, said = null;
          for (const line of code.split("\n")) {
            const reloc = line.match(/R_ARM_THM_(?:CALL|JUMP24|JUMP19|JUMP11)\s+(\S+)/);
            if (reloc) said = reloc[1];
            if (said && at) calls.get(at).add(said);
            const taken = line.match(/R_ARM_(?:ABS32|REL32)\s+(\S+)/);
            if (taken && at && frames.has(taken[1])) calls.get(at).add(taken[1]);
            said = null;
            if (reloc) continue;
            const head = line.match(/^[0-9a-f]+ <(.+)>:$/);
            if (head) { at = head[1]; if (!calls.has(at)) calls.set(at, new Set()); continue; }
            const near = line.match(/\t(b[a-z.]*)\t[0-9a-f]+ <([^+>]+)>/);
            if (near && at && (near[1] === "bl" || near[2] !== at)) said = near[2];
          }
          const roots = [...frames.keys()].filter(n => ["pd_game_size", "pd_game_start", "pd_game_update"].includes(plain(n)));
          const seen = new Set(), open = new Set(), loops = [];
          for (const root of roots) {
            if (seen.has(root)) continue;
            open.add(root);
            const st = [[root, [...(calls.get(root) ?? [])]]];
            while (st.length) {
              const [fn, left] = st.at(-1);
              const nx = left.pop();
              if (nx === undefined) { open.delete(fn); seen.add(fn); st.pop(); }
              else if (open.has(nx)) loops.push(`${plain(fn)} -> ${plain(nx)}`);
              else if (!seen.has(nx) && calls.has(nx)) { open.add(nx); st.push([nx, [...(calls.get(nx) ?? [])]]); }
            }
          }
          if (loops.length) { console.error("error: recursion detected:", loops); process.exit(1); }
          console.log(`=== StrataBlood call graph: ${seen.size} reachable fns, 0 recursion ===`);
        });
      });
    });
  ' "$out/arm-frames"
  echo "=== StrataBlood.pdx ==="
  ls -la "$pdx"
  wc -c "$pdx/pdex.bin"
fi
