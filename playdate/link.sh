#!/bin/sh
# From the repository root. The first argument is a fresh pdc source directory.
set -eu
out=$1
shift
api=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}/C_API
# Homebrew's bare compiler has no newlib. Only target data comes from the old SDK.
lib=${NEWLIB:-/usr/local/playdate/gcc-arm-none-eabi-9-2019-q4-major/arm-none-eabi}
arm-none-eabi-gcc -mcpu=cortex-m7 -mthumb -mfloat-abi=hard -mfpu=fpv5-sp-d16 \
  -D__FPU_USED=1 -DTARGET_PLAYDATE=1 -DTARGET_EXTENSION=1 -O2 -Wall ${CFLAGS:-} \
  -ffunction-sections -fdata-sections -mword-relocations -nostartfiles \
  -I"$api" -isystem "$lib/include" -L"$lib/lib/thumb/v7e-m+fp/hard" \
  -T"$api/buildsupport/link_map.ld" -Wl,--gc-sections,--emit-relocs,-Map="$out.map" \
  "$api/buildsupport/setup.c" "$@" -o "$out/pdex.elf"
arm-none-eabi-size "$out/pdex.elf"
