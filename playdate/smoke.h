// Only the separate Simulator test bundle uses this input source. Capture
// the previous update before handing the next button to the same callback.
#include <stdio.h>
static int scripted(float *delta) {
    static const char keys[] = ".AAAAAAAAAAA" "U U U" "RUUUU" "LUAAAA"
        "UUUUUAA" "DDDDA" "DDDDDA" "DDDDA" "DDDDDDA" "A"
        "B++-B" ">>....<....R....L...." "S.";
    static unsigned i;
    *delta = 0;
    if (i >= sizeof(keys)) return 0;
    if (i) {
        FILE *f = fopen(SMOKE "/screens.bin",i==1 ? "wb" : "ab");
        if (f) { fwrite(pd->graphics->getFrame(),LCD_ROWSIZE,LCD_ROWS,f); fclose(f); }
    }
    switch (keys[i++]) {
        case 'A': return kButtonA;
        case 'B': return kButtonB;
        case 'U': return kButtonUp;
        case 'D': return kButtonDown;
        case 'L': return kButtonLeft;
        case 'R': return kButtonRight;
        case '+': *delta=45; break;
        case '-': *delta=-45; break;
        case '>': *delta=30; break;
        case '<': *delta=-90; break;
        case 'S': return 64;
        case 0: {
            static char bytes[131072];
            int size=restore(NULL,0);
            if (size>0 && restore(bytes,size)==size) {
                FILE *f=fopen(SMOKE "/saved.json","wb");
                if (f) { fwrite(bytes,1,size,f); fclose(f); }
            }
            break;
        }
    }
    return 0;
}
