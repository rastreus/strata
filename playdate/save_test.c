/* The shell's own save code on a disk that loses power. sh playdate/build.sh save
   Cuts a save off at every step it takes, and starts again. What opens then has to be a whole
   save, the last one or the one before. On the console a rename will not write over a file,
   whatever the SDK's notes say, so both kinds of disk are tried. */
#include "shim.c"
#include "recovery.h"
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>

int update(void *unused) { return 0; }

static struct { char name[16]; char bytes[64]; int size; } files[4];
static struct { int file, at; } open_one;
static jmp_buf dark;
static int left, over;

static void step(void) { if (left-- == 0) longjmp(dark, 1); }
static int find(const char *name) {
    for (int i = 0; i < 4; i++) if (strcmp(files[i].name, name) == 0) return i;
    return -1;
}
static SDFile *fs_open(const char *name, FileOptions mode) {
    boundary(mode == kFileWrite ? 'W' : 'O');
    step();
    int i = find(name);
    if (mode == kFileWrite) {
        if (i < 0) i = find("");
        strcpy(files[i].name, name);
        files[i].size = 0;
    }
    if (i < 0) return NULL;
    open_one.file = i;
    open_one.at = 0;
    return (SDFile *)&open_one;
}
static int fs_write(SDFile *f, const void *bytes, unsigned n) {
    boundary('D');
    int half = n / 2, i = open_one.file;
    memcpy(files[i].bytes, bytes, half);
    files[i].size = half;
    boundary('H');
    step();
    memcpy(files[i].bytes, bytes, n);
    files[i].size = n;
    return n;
}
static int fs_read(SDFile *f, void *bytes, unsigned n) {
    boundary('L');
    memcpy(bytes, files[open_one.file].bytes, n);
    return n;
}
static int fs_close(SDFile *f) { boundary('C'); step(); return 0; }
static int fs_stat(const char *name, FileStat *info) {
    boundary('S');
    int i = find(name);
    if (i < 0) return -1;
    info->size = files[i].size;
    return 0;
}
static int fs_unlink(const char *name, int all) {
    boundary('U');
    step();
    int i = find(name);
    if (i < 0) return -1;
    files[i].name[0] = 0;
    return 0;
}
static int fs_rename(const char *from, const char *to) {
    boundary(move_op(from));
    step();
    int i = find(from), j = find(to);
    if (i < 0 || (j >= 0 && !over)) return -1;
    if (j >= 0) files[j].name[0] = 0;
    strcpy(files[i].name, to);
    return 0;
}

static const char *versions[] = { NULL, "prior bytes", "candidate bytes", "different retry" };

static void power_off(int status) { longjmp(dark, status); }

static bool slot_is(const char *name, int expected) {
    int i = find(name);
    if (expected == EMPTY) return i < 0;
    const char *bytes = versions[expected == HALF ? NEW_SAVE : expected];
    int size = (int)strlen(bytes) / (expected == HALF ? 2 : 1);
    return i >= 0 && files[i].size == size && !memcmp(files[i].bytes, bytes, size);
}

static void start_disk(bool replace, enum version initial) {
    memset(files, 0, sizeof files);
    over = replace;
    left = 1 << 20;
    active.ops = NULL;
    if (initial && !store(versions[initial], strlen(versions[initial]))) exit(2);
}

static bool run_attempt(attempt a) {
    active = a;
    position = 0;
    memset(&open_one, 0, sizeof open_one);
    switch (setjmp(dark)) {
    case CUT: return true;
    case MISMATCH: return false;
    }
    bool ok;
    if (a.write) {
        ok = store(versions[a.write], strlen(versions[a.write]));
    } else {
        char got[64];
        int n = restore(NULL, 0);
        ok = a.want == EMPTY ? n == -1 :
            n == (int)strlen(versions[a.want]) && restore(got, n) == n &&
            !memcmp(got, versions[a.want], n);
    }
    if (!ok) return false;
    boundary('E');
    return a.cut < 0;
}

int main(int argc, char **argv) {
    struct playdate_file fs = { .open = fs_open, .write = fs_write, .read = fs_read, .close = fs_close,
                                .stat = fs_stat, .unlink = fs_unlink, .rename = fs_rename };
    PlaydateAPI api = { .file = &fs };
    const char *saves[] = { "the first save", "a second save, longer" };
    int cuts = 0, lost = 0;
    static char trace[TRACE_SIZE];
    observed = trace;
    pd = &api;
    if (argc == 2 && !strcmp(argv[1], "--recovery"))
        return recovery_cases("shim", false) || recovery_cases("shim", true);
    for (over = 0; over < 2; over++) {
        for (volatile int cut = 0, whole = 0; !whole; cut++) {
            memset(files, 0, sizeof files);
            left = 1 << 20;
            if (!store(saves[0], strlen(saves[0]))) return puts("the first save failed"), 1;
            left = cut;
            if (setjmp(dark) == 0) {
                if (!store(saves[1], strlen(saves[1]))) return puts("the second save failed"), 1;
                whole = 1;
            }
            left = 1 << 20;
            char got[64];
            int n = restore(NULL, 0);
            int fits = n > 0 && n < (int)sizeof got && restore(got, n) == n;
            int last = fits && n == (int)strlen(saves[1]) && memcmp(got, saves[1], n) == 0;
            int before = fits && n == (int)strlen(saves[0]) && memcmp(got, saves[0], n) == 0;
            if (!last && (whole || !before)) {
                lost++;
                printf("lost: renames %s, cut at step %d\n", over ? "write over" : "will not write over", cut);
            }
            /* And the next save has to work from there. */
            if (!store(saves[1], strlen(saves[1])) || restore(NULL, 0) != (int)strlen(saves[1])) {
                lost++;
                printf("stuck: cut at step %d\n", cut);
            }
            cuts += !whole;
        }
    }
    printf("{\"cuts\":%d,\"lost\":%d}\n", cuts, lost);
    return lost != 0;
}
