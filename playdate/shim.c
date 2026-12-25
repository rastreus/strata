#include "pd_api.h"
#include <string.h>
#include <math.h>

static PlaydateAPI *pd;
extern int update(void *);

void present(const uint8_t *pixels) {
    memcpy(pd->graphics->getFrame(), pixels, LCD_ROWS * LCD_ROWSIZE);
    pd->graphics->markUpdatedRows(0, LCD_ROWS - 1);
}

#ifndef BENCH
static LCDFont *font;
static int saveRequested;
static PDMenuItem *still;

void banner(void) { pd->graphics->fillRect(0,215,400,25,kColorWhite); }
void paper(void) {
    pd->graphics->clear(kColorWhite);
    pd->graphics->setFont(font);
    pd->graphics->fillRect(12, 31, 376, 1, kColorBlack);
}
void words(const char *s, size_t len, int x, int y, int w, int h) {
    pd->graphics->drawTextInRect(s,len,kUTF8Encoding,x,y,w,h,kWrapWord,kAlignTextLeft);
}
void portrait(const uint32_t *bits, int n, int x, int y) {
    for (int i=0; i<n*n; ++i)
        if (bits[i/32] & (1u << (31-i%32)))
            pd->graphics->setPixel(x+i%n,y+i/n,kColorBlack);
}

static void requestSave(void *unused) { saveRequested = 1; }
#ifdef TARGET_PLAYDATE
void *pd_realloc(void *ptr, size_t size) { return pd->system->realloc(ptr, size); }
void pd_panic(void) { pd->system->error("Strata panic"); for (;;) {} }
#endif
int store(const char *bytes, unsigned len) {
    const struct playdate_file *fs = pd->file;
    SDFile *f = fs->open("new.tmp", kFileWrite);
    if (!f) return 0;
    int ok = fs->write(f,bytes,len) == (int)len;
    return fs->close(f)==0 && ok && fs->rename("new.tmp","journey.json")==0;
}
int restore(char *bytes, unsigned capacity) {
    const struct playdate_file *fs = pd->file;
    FileStat info;
    if (fs->stat("journey.json",&info) || info.size > 131072) return -1;
    if (!bytes) return info.size;
    if (capacity != info.size) return -1;
    SDFile *f = fs->open("journey.json", kFileReadData);
    if (!f) return -1;
    int n = fs->read(f,bytes,capacity);
    fs->close(f);
    return n == (int)capacity ? n : -1;
}

#ifdef SMOKE
#include "smoke.h"
#endif
int poll_input(float *delta, int *reduced) {
    PDButtons pressed;
    pd->system->getButtonState(NULL,&pressed,NULL);
    float change = pd->system->getCrankChange();
    *delta = pd->system->isCrankDocked() ? 0 : change;
    *reduced = pd->system->getMenuItemValue(still);
#ifdef SMOKE
    return scripted(delta);
#endif
    if (saveRequested) { saveRequested=0; return 64; }
    return pressed;
}
#endif

int eventHandler(PlaydateAPI *api, PDSystemEvent event, uint32_t arg) {
    if (event == kEventInit) {
        pd = api;
#ifndef BENCH
        const char *error = NULL;
#ifdef SMOKE
        pd->file->unlink("journey.json",0); // isolated .smoke bundle only
#endif
        font = pd->graphics->loadFont("Roobert-10-Bold", &error);
        if (!font) pd->system->error("%s",error);
        pd->system->addMenuItem("Save",requestSave,NULL);
        still = pd->system->addCheckmarkMenuItem("Still",pd->system->getReduceFlashing(),NULL,NULL);
#endif
        pd->system->setUpdateCallback(update, NULL);
    }
    return 0;
}
