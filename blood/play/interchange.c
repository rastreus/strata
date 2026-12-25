// Live save interchange harness linking the real Blood Playdate cartridge
// (`blood/cartridge`). Compiles in two modes:
//
//   Mac host (real filesystem DATA_DIR):
//     host-interchange ASSETS DATA_DIR OVERWRITE SCRIPT
//
//   Arm Cortex-M7 (#ifdef __arm__, Unicorn emulator, non-overwriting rename):
//     ic_run() loads journey.json from ic_journey_buf, executes ic_script_buf,
//     and writes back the resulting journey.json into ic_journey_buf.
//
// SCRIPT is a comma-separated list of tokens:
//   A, B, U, D, L, R   press button + 6 settle updates
//   C<deg>             turn crank by <deg> degrees (e.g. C17, C-46)
//   SETTLE             6 idle updates
//   SAVE               invoke system menu Save callback + 6 settle updates
//   LEAVE              send TERMINATE lifecycle event
//   ADVANCE_TALK       press A until dialogue box closes (paper != 152)
//   ADVANCE_ENDING     press A until post-victory overworld (country && "HP ")
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#ifdef __arm__
extern void *calloc(size_t n, size_t size);
extern __attribute__((noreturn)) void pdb_trap(void);
#define FAIL(...) pdb_trap()
#define assert_ok(cond) do { if (!(cond)) pdb_trap(); } while (0)
#else
#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#define FAIL(...) do { fprintf(stderr, __VA_ARGS__); exit(1); } while (0)
#define assert_ok(cond) assert(cond)
#endif

typedef struct { int32_t is_dir; uint32_t size; int32_t year, month, day, hour, minute, second; } pdb_FileStat;
typedef void (*pdb_fn)(void);
extern uint32_t pd_game_size(void);
extern void pd_game_start(void *game);
extern bool pd_game_update(void *game);
extern void pd_game_event(void *game, uint32_t event, uint32_t arg);

enum { LEFT = 1, RIGHT = 2, UP = 4, DOWN = 8, B = 16, A = 32, TERMINATE = 6 };
enum { ROOM = 1 << 20 };

static uint64_t globals[64];
static uint32_t pushed, held, clock_ms = 1000;
static float turned;
static struct { pdb_fn call; int value; } menu[4];
static int menus;
static uint32_t notes;
static uint8_t frame[12480];
static struct { bool country; int paper; char words[8192]; size_t n; } shown;
static int wide[0x10000];

static void named(char *out, const uint8_t *s, size_t n) {
    assert_ok(n < 64);
    memcpy(out, s, n);
    out[n] = 0;
}
#define NAME(z, s, n) char z[64]; named(z, s, n)

// ---------- Assets ----------
#ifdef __arm__
typedef struct { char name[32]; const uint8_t *bytes; uint32_t size; } asset;
static const uint8_t *cart(const char *name, uint32_t *size) {
    for (const asset *a = (const asset *)0x80000000; a->bytes; a++) {
        if (strcmp(a->name, name) == 0) { *size = a->size; return a->bytes; }
    }
    return NULL;
}
#else
static const char *assets_dir;
static const char *data_dir;
static int allow_overwrite = 1;
static const uint8_t *cart(const char *name, uint32_t *size) {
    static struct { char name[64]; const uint8_t *bytes; uint32_t size; } had[32];
    int i = 0;
    while (had[i].bytes) {
        if (strcmp(had[i].name, name) == 0) { *size = had[i].size; return had[i].bytes; }
        assert_ok(++i < 31);
    }
    char path[1024];
    struct stat st;
    snprintf(path, sizeof path, "%s/%s", assets_dir, name);
    int fd = open(path, O_RDONLY);
    if (fd < 0) return NULL;
    if (fstat(fd, &st) != 0) { close(fd); return NULL; }
    const void *at = mmap(NULL, (size_t)st.st_size, PROT_READ, MAP_PRIVATE, fd, 0);
    assert_ok(at != MAP_FAILED);
    close(fd);
    memcpy(had[i].name, name, strlen(name) + 1);
    had[i].bytes = at;
    *size = had[i].size = (uint32_t)st.st_size;
    return at;
}
#endif

// ---------- Files ----------
#ifdef __arm__
enum { FILES = 12 };
typedef struct { char name[32]; uint32_t size; uint8_t bytes[ROOM]; } memfile;
typedef struct { memfile files[FILES]; bool over; } memdisk;
static memdisk disk;
static struct { const uint8_t *bytes; uint32_t size, at; memfile *own; bool open; } opened[8];

static memfile *find_mem(const char *name) {
    for (int i = 0; i < FILES; i++) {
        if (strcmp(disk.files[i].name, name) == 0) return &disk.files[i];
    }
    return NULL;
}

uint64_t pdb_files_open(const uint8_t *name, size_t n, uint32_t mode) {
    NAME(z, name, n);
    int k = 0;
    while (opened[k].open) assert_ok(++k < 8);
    memset(&opened[k], 0, sizeof opened[k]);
    if (mode == 1) {
        if ((opened[k].bytes = cart(z, &opened[k].size)) == NULL) return 0;
    } else {
        memfile *f = find_mem(z);
        if (mode == 4) {
            if (f == NULL) { f = find_mem(""); assert_ok(f != NULL); memcpy(f->name, z, n + 1); }
            f->size = 0;
        }
        if (f == NULL) return 0;
        opened[k].own = f;
        opened[k].bytes = f->bytes;
        opened[k].size = f->size;
    }
    opened[k].open = true;
    return (uint64_t)k + 1;
}
int32_t pdb_files_close(uint64_t f) { opened[f - 1].open = false; return 0; }
int32_t pdb_files_flush(uint64_t f) { (void)f; return 0; }
int32_t pdb_files_read(uint64_t f, uint8_t *out, size_t n) {
    uint32_t has = opened[f - 1].size - opened[f - 1].at;
    if (n > has) n = has;
    memcpy(out, opened[f - 1].bytes + opened[f - 1].at, n);
    opened[f - 1].at += (uint32_t)n;
    return (int32_t)n;
}
int32_t pdb_files_write(uint64_t f, const uint8_t *in, size_t n) {
    memfile *o = opened[f - 1].own;
    assert_ok(o && o->size + n <= ROOM);
    memcpy(o->bytes + o->size, in, n);
    o->size += (uint32_t)n;
    return (int32_t)n;
}
int32_t pdb_files_seek(uint64_t f, int32_t at, uint32_t whence) {
    opened[f - 1].at = (uint32_t)at;
    return (whence == 0 && (uint32_t)at <= opened[f - 1].size) ? 0 : -1;
}
int32_t pdb_files_stat(const uint8_t *name, size_t n, pdb_FileStat *out) {
    NAME(z, name, n);
    memfile *f = find_mem(z);
    if (f) { out->size = f->size; out->is_dir = 0; return 0; }
    if (cart(z, &out->size)) { out->is_dir = 0; return 0; }
    return -1;
}
int32_t pdb_files_unlink(const uint8_t *name, size_t n, bool all) {
    (void)all;
    NAME(z, name, n);
    memfile *f = find_mem(z);
    if (f == NULL) return -1;
    f->name[0] = 0;
    return 0;
}
int32_t pdb_files_rename(const uint8_t *from, size_t fn, const uint8_t *to, size_t tn) {
    NAME(a, from, fn);
    NAME(b, to, tn);
    memfile *f = find_mem(a), *t = find_mem(b);
    if (f == NULL || (t != NULL && !disk.over)) return -1;
    if (t != NULL) t->name[0] = 0;
    memcpy(f->name, b, tn + 1);
    return 0;
}
#else
static struct { int fd; const uint8_t *bytes; uint32_t size, at; bool open; } opened[16];
static void data_path(char *out, size_t cap, const char *name) {
    int n = snprintf(out, cap, "%s/%s", data_dir, name);
    assert_ok(n > 0 && (size_t)n < cap);
}

uint64_t pdb_files_open(const uint8_t *name, size_t n, uint32_t mode) {
    NAME(z, name, n);
    int k = 0;
    while (opened[k].open) assert_ok(++k < 16);
    memset(&opened[k], 0, sizeof opened[k]);
    opened[k].fd = -1;
    if (mode == 1) {
        if ((opened[k].bytes = cart(z, &opened[k].size)) == NULL) return 0;
    } else {
        char path[1024];
        data_path(path, sizeof path, z);
        int flags = (mode == 4) ? (O_RDWR | O_CREAT | O_TRUNC) : O_RDONLY;
        int fd = open(path, flags, 0644);
        if (fd < 0) return 0;
        opened[k].fd = fd;
    }
    opened[k].open = true;
    return (uint64_t)k + 1;
}
int32_t pdb_files_close(uint64_t f) {
    if (opened[f - 1].fd >= 0) close(opened[f - 1].fd);
    opened[f - 1].fd = -1;
    opened[f - 1].open = false;
    return 0;
}
int32_t pdb_files_flush(uint64_t f) {
    if (opened[f - 1].fd >= 0) fsync(opened[f - 1].fd);
    return 0;
}
int32_t pdb_files_read(uint64_t f, uint8_t *out, size_t n) {
    if (opened[f - 1].fd >= 0) return (int32_t)read(opened[f - 1].fd, out, n);
    uint32_t has = opened[f - 1].size - opened[f - 1].at;
    if (n > has) n = has;
    memcpy(out, opened[f - 1].bytes + opened[f - 1].at, n);
    opened[f - 1].at += (uint32_t)n;
    return (int32_t)n;
}
int32_t pdb_files_write(uint64_t f, const uint8_t *in, size_t n) {
    assert_ok(opened[f - 1].fd >= 0);
    return (int32_t)write(opened[f - 1].fd, in, n);
}
int32_t pdb_files_seek(uint64_t f, int32_t at, uint32_t whence) {
    if (opened[f - 1].fd >= 0) return lseek(opened[f - 1].fd, at, (int)whence) < 0 ? -1 : 0;
    opened[f - 1].at = (uint32_t)at;
    return (whence == 0 && (uint32_t)at <= opened[f - 1].size) ? 0 : -1;
}
int32_t pdb_files_stat(const uint8_t *name, size_t n, pdb_FileStat *out) {
    NAME(z, name, n);
    char path[1024];
    data_path(path, sizeof path, z);
    struct stat st;
    if (stat(path, &st) == 0) {
        out->is_dir = S_ISDIR(st.st_mode) ? 1 : 0;
        out->size = (uint32_t)st.st_size;
        return 0;
    }
    if (cart(z, &out->size)) { out->is_dir = 0; return 0; }
    return -1;
}
int32_t pdb_files_unlink(const uint8_t *name, size_t n, bool all) {
    (void)all;
    NAME(z, name, n);
    char path[1024];
    data_path(path, sizeof path, z);
    return unlink(path);
}
int32_t pdb_files_rename(const uint8_t *from, size_t fn, const uint8_t *to, size_t tn) {
    NAME(a, from, fn);
    NAME(b, to, tn);
    char pa[1024], pb[1024];
    data_path(pa, sizeof pa, a);
    data_path(pb, sizeof pb, b);
    struct stat st;
    if (!allow_overwrite && stat(pb, &st) == 0) return -1;
    return rename(pa, pb);
}
#endif

// ---------- Font & graphics ----------
static void read_font(void) {
    uint32_t size = 0, i = 0;
    const uint8_t *s = cart("Strata-10.fnt", &size);
    assert_ok(s != NULL);
    while (i < size) {
        uint32_t c = 0, n = 1;
        if (size - i > 5 && memcmp(s + i, "space", 5) == 0) { c = ' '; n = 5; }
        else if (s[i] < 0x80) c = s[i];
        else if (s[i] < 0xe0) { c = ((s[i] & 31u) << 6) | (s[i + 1] & 63u); n = 2; }
        else if (s[i] < 0xf0) { c = ((s[i] & 15u) << 12) | ((s[i + 1] & 63u) << 6) | (s[i + 2] & 63u); n = 3; }
        i += n;
        if (i < size && c > 31 && s[i] == '\t') {
            int w = 0;
            while (s[i] == '\t' || (s[i] >= '0' && s[i] <= '9')) {
                if (s[i] != '\t') w = w * 10 + (s[i] - '0');
                i++;
            }
            wide[c] = w + 1;
        }
        while (i < size && s[i] != '\n') i++;
        i++;
    }
}
int32_t pdb_graphics_text_width(uint64_t font, const uint8_t *s, size_t n, uint32_t encoding, int32_t tracking) {
    (void)font; (void)encoding; (void)tracking;
    int32_t w = 0;
    for (size_t i = 0; i < n;) {
        uint32_t c = s[i++];
        if (c >= 0xe0) { c = ((c & 15u) << 12) | ((s[i] & 63u) << 6) | (s[i + 1] & 63u); i += 2; }
        else if (c >= 0xc0) { c = ((c & 31u) << 6) | (s[i] & 63u); i++; }
        if (c != '\n' && wide[c & 0xffff] == 0) FAIL("no glyph for U+%04X\n", c);
        w += wide[c & 0xffff];
    }
    return w;
}
int32_t pdb_graphics_draw_text(const uint8_t *s, size_t n, uint32_t encoding, int32_t x, int32_t y) {
    int32_t w = pdb_graphics_text_width(0, s, n, encoding, 0);
    if (x < 0 || x + w > 401 || y < 0 || y + 14 > 240) {
        FAIL("words off the screen at %d,%d width %d: %.*s\n", x, y, w, (int)n, s);
    }
    if (shown.n + n + 2 < sizeof shown.words) {
        memcpy(shown.words + shown.n, s, n);
        shown.n += n;
        shown.words[shown.n++] = '\n';
        shown.words[shown.n] = 0;
    }
    return w;
}
void pdb_graphics_clear(uint32_t c) { (void)c; shown.paper = 0; }
void pdb_graphics_draw_bitmap(uint64_t b, int32_t x, int32_t y, uint32_t flip) { (void)b; (void)x; (void)y; (void)flip; }
void pdb_graphics_draw_rect(int32_t x, int32_t y, int32_t w, int32_t h, uint32_t c) { (void)x; (void)y; (void)w; (void)h; (void)c; }
void pdb_graphics_fill_ellipse(int32_t x, int32_t y, int32_t w, int32_t h, float a, float b, uint32_t c) { (void)x; (void)y; (void)w; (void)h; (void)a; (void)b; (void)c; }
void pdb_graphics_fill_rect(int32_t x, int32_t y, int32_t w, int32_t h, uint32_t c) { (void)x; (void)h; (void)c; if (w == 400 && y < shown.paper) shown.paper = y; }
uint64_t pdb_graphics_load_bitmap(const uint8_t *p, size_t n) { (void)p; (void)n; return 1; }
uint64_t pdb_graphics_load_font(const uint8_t *p, size_t n) { (void)p; (void)n; return 1; }
void pdb_graphics_mark_updated_rows(int32_t a, int32_t b) { (void)a; (void)b; }
uint64_t pdb_graphics_new_bitmap(int32_t w, int32_t h, uint32_t c) { (void)w; (void)h; (void)c; return 1; }
uint32_t pdb_graphics_read_frame(uint32_t at, uint8_t *out, size_t n) { memcpy(out, frame + at, n); return (uint32_t)n; }
uint32_t pdb_graphics_write_frame(uint32_t at, const uint8_t *in, size_t n) { assert_ok(at + n <= sizeof frame); memcpy(frame + at, in, n); shown.country = true; return (uint32_t)n; }
uint32_t pdb_graphics_set_draw_mode(uint32_t m) { (void)m; return 0; }
void pdb_graphics_set_font(uint64_t f) { (void)f; }
uint32_t pdb_graphics_write_bitmap(uint64_t b, uint32_t at, const uint8_t *in, size_t n) { (void)b; (void)at; (void)in; return (uint32_t)n; }
uint32_t pdb_graphics_write_bitmap_mask(uint64_t b, uint32_t at, const uint8_t *in, size_t n) { (void)b; (void)at; (void)in; return (uint32_t)n; }

// ---------- Sound, system, memory ----------
uint32_t pdb_sound_time(void) { return clock_ms * 44; }
uint64_t pdb_synths_envelope(uint64_t s) { (void)s; return 1; }
uint64_t pdb_synths_new(void) { return 1; }
void pdb_envelopes_set_curvature(uint64_t e, float a) { (void)e; (void)a; }
void pdb_synths_play_note(uint64_t s, float hz, float vel, float len, uint32_t when) { (void)s; (void)hz; (void)vel; (void)len; (void)when; notes++; }
void pdb_synths_set_attack_time(uint64_t s, float t) { (void)s; (void)t; }
void pdb_synths_set_decay_time(uint64_t s, float t) { (void)s; (void)t; }
void pdb_synths_set_release_time(uint64_t s, float t) { (void)s; (void)t; }
void pdb_synths_set_sustain_level(uint64_t s, float t) { (void)s; (void)t; }
void pdb_synths_set_waveform(uint64_t s, uint32_t w) { (void)s; (void)w; }
void pdb_synths_stop(uint64_t s) { (void)s; }
void pdb_display_set_refresh_rate(float r) { (void)r; }
void pdb_system_log(const uint8_t *m, size_t n) { (void)m; (void)n; }
bool pdb_system_reduce_flashing(void) { return false; }
void pdb_system_set_auto_lock_disabled(bool b) { (void)b; }
uint32_t pdb_system_seconds_since_epoch(uint32_t *ms) { *ms = 7; return 820000000; }
uint64_t pdb_memory_global(uint32_t slot) { return globals[slot]; }
void pdb_memory_set_global(uint32_t slot, uint64_t v) { globals[slot] = v; }
uint64_t pdb_system_add_menu_item(const uint8_t *t, size_t n, pdb_fn f, uint32_t c) { (void)t; (void)n; (void)c; menu[menus].call = f; return (uint64_t)++menus; }
uint64_t pdb_system_add_checkmark_menu_item(const uint8_t *t, size_t n, int32_t v, pdb_fn f, uint32_t c) { (void)t; (void)n; (void)f; (void)c; menu[menus].value = v; return (uint64_t)++menus; }
int32_t pdb_system_menu_item_value(uint64_t m) { return menu[m - 1].value; }
void pdb_system_button_state(uint32_t *c, uint32_t *p, uint32_t *r) { *c = held; *p = pushed; *r = 0; pushed = 0; }
float pdb_system_crank_change(void) { float t = turned; turned = 0; return t; }
bool pdb_system_is_crank_docked(void) { return false; }
uint32_t pdb_system_milliseconds(void) { return clock_ms; }
#ifdef __arm__
void pdb_system_reset_elapsed_time(void) {}
float pdb_system_elapsed_time(void) { return 0; }
#else
static struct timespec from_ts;
void pdb_system_reset_elapsed_time(void) { clock_gettime(CLOCK_MONOTONIC, &from_ts); }
float pdb_system_elapsed_time(void) {
    struct timespec now;
    clock_gettime(CLOCK_MONOTONIC, &now);
    return (float)(now.tv_sec - from_ts.tv_sec) + (float)(now.tv_nsec - from_ts.tv_nsec) / 1e9f;
}
#endif

// ---------- Script runner ----------
static bool tick(void *game, uint32_t keys, float turn) {
    pushed = keys;
    turned = turn;
    clock_ms += 33;
    bool prev_c = shown.country;
    int prev_p = shown.paper;
    size_t prev_n = shown.n;
    static char prev_w[8192];
    memcpy(prev_w, shown.words, prev_n + 1);
    shown.country = false;
    shown.paper = 240;
    shown.n = 0;
    shown.words[0] = 0;
    bool drew = pd_game_update(game);
    if (!drew) {
        shown.country = prev_c;
        shown.paper = prev_p;
        shown.n = prev_n;
        memcpy(shown.words, prev_w, prev_n + 1);
    }
    return drew;
}
static void settle(void *game) { for (int i = 0; i < 6; i++) tick(game, 0, 0.0f); }
static void press(void *game, uint32_t key) { tick(game, key, 0.0f); settle(game); }
static bool says(const char *s) {
    size_t slen = strlen(s);
    if (slen == 0) return true;
    for (size_t i = 0; i + slen <= shown.n; i++) {
        if (memcmp(shown.words + i, s, slen) == 0) return true;
    }
    return false;
}

static int parse_int(const char *s, size_t n) {
    int neg = 0, v = 0;
    size_t i = 0;
    if (i < n && s[i] == '-') { neg = 1; i++; }
    while (i < n && s[i] >= '0' && s[i] <= '9') { v = v * 10 + (s[i] - '0'); i++; }
    return neg ? -v : v;
}

static void run_script(void *game, const char *script, size_t slen) {
    settle(game);
    size_t i = 0;
    while (i < slen) {
        while (i < slen && (script[i] == ',' || script[i] == ' ')) i++;
        size_t start = i;
        while (i < slen && script[i] != ',') i++;
        size_t len = i - start;
        const char *tok = script + start;
        if (len == 0) continue;
        if (len == 1 && tok[0] == 'A') press(game, A);
        else if (len == 1 && tok[0] == 'B') press(game, B);
        else if (len == 1 && tok[0] == 'U') press(game, UP);
        else if (len == 1 && tok[0] == 'D') press(game, DOWN);
        else if (len == 1 && tok[0] == 'L') press(game, LEFT);
        else if (len == 1 && tok[0] == 'R') press(game, RIGHT);
        else if (tok[0] == 'C') tick(game, 0, (float)parse_int(tok + 1, len - 1));
        else if (len == 6 && memcmp(tok, "SETTLE", 6) == 0) settle(game);
        else if (len == 4 && memcmp(tok, "SAVE", 4) == 0) { assert_ok(menus >= 1 && menu[0].call); menu[0].call(); settle(game); }
        else if (len == 5 && memcmp(tok, "LEAVE", 5) == 0) pd_game_event(game, TERMINATE, 0);
        else if (len == 12 && memcmp(tok, "ADVANCE_TALK", 12) == 0) {
            int guard = 0;
            while (shown.paper == 152 && guard++ < 40) press(game, A);
        } else if (len == 14 && memcmp(tok, "ADVANCE_ENDING", 14) == 0) {
            int guard = 0;
            while (!(shown.country && says("HP ")) && guard++ < 20) press(game, A);
        } else {
            FAIL("unknown token: %.*s\n", (int)len, tok);
        }
    }
}

#ifdef __arm__
uint64_t __atomic_load_8(const volatile void *p, int order) { (void)order; return *(const volatile uint64_t *)p; }
void __atomic_store_8(volatile void *p, uint64_t v, int order) { (void)order; *(volatile uint64_t *)p = v; }
bool __atomic_compare_exchange_8(volatile void *p, void *expected, uint64_t v, bool weak, int success, int failure) {
    (void)weak; (void)success; (void)failure;
    uint64_t now = *(const volatile uint64_t *)p;
    if (now != *(uint64_t *)expected) { *(uint64_t *)expected = now; return false; }
    *(volatile uint64_t *)p = v;
    return true;
}
uint64_t __atomic_fetch_add_8(volatile void *p, uint64_t v, int order) {
    (void)order;
    uint64_t old = *(const volatile uint64_t *)p;
    *(volatile uint64_t *)p = old + v;
    return old;
}

uint8_t ic_journey_buf[ROOM];
uint32_t ic_journey_len;
char ic_script_buf[1024];
uint32_t ic_script_len;
uint32_t ic_paper;
uint32_t ic_country;
uint32_t ic_words_len;
char ic_words_buf[8192];

int ic_run(void) {
    memset(&disk, 0, sizeof disk);
    memset(opened, 0, sizeof opened);
    memset(globals, 0, sizeof globals);
    memset(menu, 0, sizeof menu);
    memset(&shown, 0, sizeof shown);
    menus = 0;
    pushed = held = 0;
    turned = 0.0f;
    clock_ms = 1000;
    disk.over = false; // Playdate OS 3.1.2 hardware: rename does not overwrite

    if (ic_journey_len > 0) {
        memcpy(disk.files[0].name, "journey.json", 13);
        disk.files[0].size = ic_journey_len;
        memcpy(disk.files[0].bytes, ic_journey_buf, ic_journey_len);
    }
    read_font();
    void *game = calloc(1, pd_game_size());
    assert_ok(game != NULL);
    pd_game_start(game);
    run_script(game, ic_script_buf, ic_script_len);

    ic_paper = (uint32_t)shown.paper;
    ic_country = shown.country ? 1u : 0u;
    ic_words_len = (uint32_t)shown.n;
    memcpy(ic_words_buf, shown.words, shown.n + 1);

    memfile *out = find_mem("journey.json");
    if (out) {
        ic_journey_len = out->size;
        memcpy(ic_journey_buf, out->bytes, out->size);
    } else {
        ic_journey_len = 0;
    }
    // Check no stray temp files remain after save
    if (find_mem("new.tmp") || find_mem("old.tmp")) return 2;
    return 0;
}
#else
static void print_json_str(const char *s, size_t n) {
    putchar('"');
    for (size_t i = 0; i < n; i++) {
        unsigned char c = (unsigned char)s[i];
        if (c == '"') fputs("\\\"", stdout);
        else if (c == '\\') fputs("\\\\", stdout);
        else if (c == '\n') fputs("\\n", stdout);
        else if (c == '\r') fputs("\\r", stdout);
        else if (c == '\t') fputs("\\t", stdout);
        else if (c < 0x20) printf("\\u%04x", c);
        else putchar(c);
    }
    putchar('"');
}

int main(int argc, char **argv) {
    if (argc != 5) FAIL("usage: host-interchange ASSETS DATA_DIR OVERWRITE SCRIPT\n");
    assets_dir = argv[1];
    data_dir = argv[2];
    allow_overwrite = atoi(argv[3]) != 0;
    const char *script = argv[4];
    read_font();
    void *game = calloc(1, pd_game_size());
    assert_ok(game != NULL);
    pd_game_start(game);
    run_script(game, script, strlen(script));
    printf("{\"ok\":true,\"country\":%s,\"paper\":%d,\"notes\":%u,\"words\":",
           shown.country ? "true" : "false", shown.paper, notes);
    print_json_str(shown.words, shown.n);
    printf("}\n");
    return 0;
}
#endif
