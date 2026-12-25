#!/bin/sh
# Wrapper supplying newlib headers and target archives from the existing
# Playdate GCC 9 toolchain to Homebrew's arm64 arm-none-eabi-gcc.
set -eu
lib=${NEWLIB:-/usr/local/playdate/gcc-arm-none-eabi-9-2019-q4-major/arm-none-eabi}
exec /opt/homebrew/bin/arm-none-eabi-gcc \
  -isystem "$lib/include" \
  -L"$lib/lib/thumb/v7e-m+fp/hard" \
  "$@"
