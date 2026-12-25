#!/bin/sh
set -eu
exec "$WEB_LD" "$@" "$WEB_ABI" --strip-all
