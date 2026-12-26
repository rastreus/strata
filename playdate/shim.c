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
// How many lines words come to in the window of a conversation, and one page of them.
enum { TALK_ROWS = 4, TALK_LINE = 16, TALK_WIDE = 376, WINDOW = 157, PLATE = 147 };
int talk_lines(const char *s, size_t len) {
    int line = pd->graphics->getFontHeight(font);
    return (pd->graphics->getTextHeightForMaxWidth(font,s,len,TALK_WIDE,kUTF8Encoding,kWrapWord,0,TALK_LINE-line) + TALK_LINE-1) / TALK_LINE;
}
void talk_page(const char *s, size_t len, int page) {
    int y = WINDOW + 11, line = pd->graphics->getFontHeight(font);
    pd->graphics->setTextLeading(TALK_LINE - line);
    pd->graphics->setClipRect(5, y, 390, TALK_ROWS * TALK_LINE);
    pd->graphics->drawTextInRect(s,len,kUTF8Encoding,12,y - page*TALK_ROWS*TALK_LINE,TALK_WIDE,(page+1)*TALK_ROWS*TALK_LINE,kWrapWord,kAlignTextLeft);
    pd->graphics->clearClipRect();
    pd->graphics->setTextLeading(0);
}
// Rows of the country go off the top, so that who speaks stands over the window and not behind it.
void raise_country(void) {
    uint8_t *frame = pd->graphics->getFrame();
    memmove(frame, frame + 46*LCD_ROWSIZE, (LCD_ROWS-46)*LCD_ROWSIZE);
    pd->graphics->setFont(font);
}
static void plate(const char *s, size_t len, int x, int right) {
    int w = pd->graphics->getTextWidth(font,s,len,kUTF8Encoding,0) + 14;
    if (right) x -= w;
    pd->graphics->fillRect(x-2,PLATE-2,w+4,18,kColorWhite);
    pd->graphics->fillRect(x,PLATE,w,18,kColorBlack);
    pd->graphics->setDrawMode(kDrawModeFillWhite);
    pd->graphics->drawText(s,len,kUTF8Encoding,x+7,PLATE+2);
    pd->graphics->setDrawMode(kDrawModeCopy);
}
// The same window as blood/play/draw.blood has, over the lower part of whatever is there.
void talk_window(const char *name, size_t n, const char *mark, size_t m) {
    pd->graphics->fillRect(0,WINDOW-2,400,242-WINDOW,kColorWhite);
    pd->graphics->fillRect(3,WINDOW,394,238-WINDOW,kColorBlack);
    pd->graphics->fillRect(5,WINDOW+2,390,234-WINDOW,kColorWhite);
    if (n) plate(name,n,12,0);
    if (m) plate(mark,m,388,1);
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
    int ok = fs->write(f, bytes, len) == (int)len;
    if (fs->close(f) != 0 || !ok) return 0;
    if (fs->rename("new.tmp", "journey.json") == 0) return 1;
    fs->unlink("old.tmp", 0);
    int backed = fs->rename("journey.json", "old.tmp") == 0;
    if (fs->rename("new.tmp", "journey.json") == 0) {
        if (backed) fs->unlink("old.tmp", 0);
        return 1;
    }
    if (backed) fs->rename("old.tmp", "journey.json");
    return 0;
}
int restore(char *bytes, unsigned capacity) {
    const struct playdate_file *fs = pd->file;
    FileStat info;
    // Power that goes between store's two renames leaves the save before, under its other name.
    if (fs->stat("journey.json",&info) && (fs->rename("old.tmp","journey.json") || fs->stat("journey.json",&info))) return -1;
    if (info.size > 131072) return -1;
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
#ifdef MEASURE
static volatile int pendingCmd = 0;
static void on_serial_msg(const char *data) {
    if (!data) return;
    if (strcmp(data, "boot") == 0) pendingCmd = 1;
    else if (strcmp(data, "mem") == 0) pendingCmd = 2;
    else if (strcmp(data, "script") == 0) pendingCmd = 3;
    else if (strcmp(data, "sweep") == 0) pendingCmd = 4;
}
int poll_measure_cmd(void) {
    int c = pendingCmd;
    pendingCmd = 0;
    return c;
}
void timer_reset(void) { pd->system->resetElapsedTime(); }
uint32_t timer_us(void) { return (uint32_t)(pd->system->getElapsedTime() * 1000000.0f); }
void hw_log_boot(uint32_t us, uint32_t live, uint32_t peak, uint32_t live_hdr, uint32_t peak_hdr, uint32_t allocs) {
    pd->system->logToConsole("[M] boot us=%u live=%u peak=%u live_hdr=%u peak_hdr=%u allocs=%u",
        (unsigned)us, (unsigned)live, (unsigned)peak, (unsigned)live_hdr, (unsigned)peak_hdr, (unsigned)allocs);
}
void hw_log_mem(uint32_t live, uint32_t peak, uint32_t live_hdr, uint32_t peak_hdr, uint32_t allocs) {
    pd->system->logToConsole("[M] mem live=%u peak=%u live_hdr=%u peak_hdr=%u allocs=%u",
        (unsigned)live, (unsigned)peak, (unsigned)live_hdr, (unsigned)peak_hdr, (unsigned)allocs);
}
void hw_log_frame(const char *tag, uint32_t idx, int px_x10, int py_x10, int deg,
                  uint32_t turn_us, uint32_t prep_us, uint32_t render_us, uint32_t draw_us, uint32_t update_us) {
    pd->system->logToConsole("[M] frame tag=%s i=%u px=%d py=%d deg=%d turn=%u prep=%u render=%u draw=%u update=%u",
        tag, (unsigned)idx, px_x10, py_x10, deg,
        (unsigned)turn_us, (unsigned)prep_us, (unsigned)render_us, (unsigned)draw_us, (unsigned)update_us);
}
void hw_log_passes(const char *tag, uint32_t idx,
                   uint32_t mix, uint32_t ground, uint32_t blocks, uint32_t stands,
                   uint32_t outline, uint32_t develop, uint32_t figures, uint32_t present_us) {
    pd->system->logToConsole("[M] pass tag=%s i=%u mix=%u ground=%u blocks=%u stands=%u outline=%u develop=%u figures=%u present=%u",
        tag, (unsigned)idx, (unsigned)mix, (unsigned)ground, (unsigned)blocks, (unsigned)stands,
        (unsigned)outline, (unsigned)develop, (unsigned)figures, (unsigned)present_us);
}
void hw_log_tag(const char *tag) {
    pd->system->logToConsole("[M] %s", tag);
}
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
        pd->file->unlink("old.tmp",0);
#endif
#ifdef MEASURE
        pd->file->unlink("journey.json",0); // isolated .measure bundle only
        pd->file->unlink("old.tmp",0);
        pd->system->setAutoLockDisabled(1);
        pd->system->setSerialMessageCallback(on_serial_msg);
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
