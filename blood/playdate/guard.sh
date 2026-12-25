#!/bin/sh
# Fails if an Arm build has what a Playdate cannot load or run: sh guard.sh ELF
#   MOVW/MOVT pairs, which its loader does not relocate, and double precision or d16 to d31,
#   which its processor does not have. PLAYDATE.md, phase 15, has the crashes.
# The build has to be linked with --emit-relocs. One with nothing to look at fails as well.
set -eu
elf=$1
seen=$(mktemp -d)
trap 'rm -rf "$seen"' EXIT
arm-none-eabi-readelf -rW "$elf" > "$seen/relocs"
arm-none-eabi-objdump -d "$elf" > "$seen/code"
awk -F'\t' 'NF >= 3 && $3 ~ /^v/ { print $3, $4 }' "$seen/code" > "$seen/float"
count() { grep -cE "$1" "$2" || true; }
relocs=$(count 'R_ARM_' "$seen/relocs")
pairs=$(count 'R_ARM_THM_MOV[WT]' "$seen/relocs")
float=$(count . "$seen/float")
double=$(count '\.f64|(^|[^a-z0-9])d(1[6-9]|2[0-9]|3[01])([^0-9]|$)' "$seen/float")
echo "{\"guard\":\"$(basename "$elf")\",\"relocations\":$relocs,\"movw_movt\":$pairs,\"float\":$float,\"double\":$double}"
[ "$relocs" -gt 0 ] || { echo "error: $elf keeps no relocations, so none can be checked" >&2; exit 1; }
[ "$float" -gt 0 ] || { echo "error: $elf has no floating point, so none can be checked" >&2; exit 1; }
[ "$pairs" -eq 0 ] || { echo "error: MOVW/MOVT relocations remain in $elf" >&2; exit 1; }
[ "$double" -eq 0 ] || { echo "error: double-precision or d16-d31 instructions remain in $elf" >&2; exit 1; }
