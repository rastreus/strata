#!/bin/sh
set -eu
sdk=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}
out=target/proof
mkdir -p "$out/Source"
cat > "$out/proof.c" <<'C'
#include "pd_api.h"
int eventHandler(PlaydateAPI *pd, PDSystemEvent event, uint32_t arg) {
    if (event == kEventInit) pd->system->logToConsole("Strata");
    return 0;
}
C
printf 'name=Proof\nbundleID=com.rastreus.proof\n' > "$out/Source/pdxinfo"
sh playdate/link.sh "$out/Source" "$out/proof.c"
"$sdk/bin/pdc" "$out/Source" "$out/Proof.pdx"
wc -c "$out/Proof.pdx/pdex.bin"
