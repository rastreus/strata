// The phone's disk, for the publication contract in SAVE-RECOVERY-MODEL.md.
// store.blood decides every call and its order, as it does on a Playdate. What
// the contract takes for granted of a disk and iOS does not give is made up here.
//
//   Completed calls persist in order. APFS may keep a rename and lose the bytes
//   under it. So a scratch file is behind a barrier before it is closed, and each
//   change of a name is flushed before the next call.
//
//   Absent means absent. A file under data protection, or on a failing disk, has
//   an error of its own. store.blood asks only whether a call failed, so after
//   any other error every change is refused until the journey has been read.
#include "Storage.h"
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#ifndef STORAGE_TEST
#ifdef DEBUG
static bool refusing;
static char counted;
static int calls = -1;
void storage_fault(bool refuse, char op, int n) { refusing = refuse; counted = op; calls = n; }
static void boundary(char op) {
    if (calls < 0 || (counted && counted != op)) return;
    counted = 0;
    if (calls-- == 0) _exit(9);
}
#else
enum { refusing = false };
#define boundary(op) ((void)0)
#endif
static char move_op(const char *from) {
    return !strcmp(from, "new.tmp") ? 'I' : !strcmp(from, "old.tmp") ? 'R' : 'B';
}
#endif

enum { READ = 1, WRITE = 4, HANDLES = 8 };
static int art = -1, journeys = -1;
static bool locked;
static struct { int fd; bool own, journey, writing; } opened[HANDLES];
typedef struct { int32_t directory; uint32_t size; int32_t date[6]; } FileInfo;

bool storage_open(const char *a, const char *j) {
    if (art >= 0) close(art);
    if (journeys >= 0) close(journeys);
    art = open(a, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    journeys = open(j, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    locked = journeys < 0;
    for (int i = 0; i < HANDLES; i++) opened[i].fd = -1;
    return art >= 0 && journeys >= 0;
}
bool storage_locked(void) { return locked; }

static bool terminated(char out[64], const uint8_t *name, size_t n) {
    if (n >= 64) return false;
    memcpy(out, name, n);
    out[n] = 0;
    return true;
}
static bool is_journey(const char *name) { return !strcmp(name, "journey.json"); }

// The change of name has been made by now, and is what publishes. A flush that
// fails cannot take it back, so it is not reported as a change that failed.
static void keep_names(void) {
    if (fcntl(journeys, F_FULLFSYNC) != 0) (void)fsync(journeys);
}

int32_t pdb_files_stat(const uint8_t *p, size_t n, FileInfo *info) {
    char name[64];
    struct stat st;
    if (!terminated(name, p, n)) return -1;
    if (is_journey(name)) boundary('S');
    if (journeys < 0) return -1;
    if (fstatat(journeys, name, &st, 0) != 0) {
        if (errno != ENOENT) { locked = true; return -1; }
        if (is_journey(name)) locked = false;
        if (fstatat(art, name, &st, 0) != 0) return -1;
    }
    *info = (FileInfo){ .directory = S_ISDIR(st.st_mode), .size = (uint32_t)st.st_size };
    return 0;
}

uint64_t pdb_files_open(const uint8_t *p, size_t n, uint32_t mode) {
    char name[64];
    int k = 0;
    if (!terminated(name, p, n)) return 0;
    while (opened[k].fd >= 0) if (++k == HANDLES) return 0;
    bool own = mode != READ, writing = mode == WRITE;
    if (own) boundary(writing ? 'W' : 'O');
    if (writing && locked) return 0;
    int fd = writing ? openat(journeys, name, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, 0600)
                     : openat(own ? journeys : art, name, O_RDONLY | O_CLOEXEC);
    // Size and date can be had of a protected file. Its bytes cannot.
    if (fd < 0 && own && !writing && errno != ENOENT) locked = true;
    if (fd < 0) return 0;
    opened[k].fd = fd;
    opened[k].own = own;
    opened[k].writing = writing;
    opened[k].journey = is_journey(name);
    return (uint64_t)k + 1;
}

int32_t pdb_files_read(uint64_t f, void *out, size_t n) {
    if (opened[f - 1].own) boundary('L');
    ssize_t got;
    do got = read(opened[f - 1].fd, out, n); while (got < 0 && errno == EINTR);
    if (opened[f - 1].journey) locked = got < 0;
    return (int32_t)got;
}

static bool put(int fd, const uint8_t *bytes, size_t n) {
    while (n) {
        ssize_t did = write(fd, bytes, n);
        if (did < 0 && errno == EINTR) continue;
        if (did <= 0) return false;
        bytes += did;
        n -= (size_t)did;
    }
    return true;
}
// In two halves, so that the lanes cut the power in the middle of the very
// calls that the app makes.
int32_t pdb_files_write(uint64_t f, const uint8_t *in, size_t n) {
    int fd = opened[f - 1].fd;
    boundary('D');
    if (!put(fd, in, n / 2)) return -1;
    boundary('H');
    return put(fd, in + n / 2, n - n / 2) ? (int32_t)n : -1;
}

int32_t pdb_files_close(uint64_t f) {
    int fd = opened[f - 1].fd;
    if (opened[f - 1].own) boundary('C');
    bool kept = !opened[f - 1].writing || fcntl(fd, F_BARRIERFSYNC) == 0 || fsync(fd) == 0;
    opened[f - 1].fd = -1;
    return close(fd) == 0 && kept ? 0 : -1;
}

int32_t pdb_files_seek(uint64_t f, int32_t at, uint32_t whence) {
    return lseek(opened[f - 1].fd, at, (int)whence) < 0 ? -1 : 0;
}

int32_t pdb_files_unlink(const uint8_t *p, size_t n, bool all) {
    char name[64];
    if (!terminated(name, p, n)) return -1;
    boundary('U');
    if (locked || unlinkat(journeys, name, 0) != 0) return -1;
    keep_names();
    return 0;
}

int32_t pdb_files_rename(const uint8_t *p, size_t n, const uint8_t *q, size_t m) {
    char from[64], to[64];
    if (!terminated(from, p, n) || !terminated(to, q, m)) return -1;
    char op = move_op(from);
    if (is_journey(to) || !strcmp(to, "old.tmp")) boundary(op);
    // A repair only ever fills an empty name. Here a rename could write over it.
    unsigned how = refusing || op == 'R' ? RENAME_EXCL : 0;
    if (locked || renameatx_np(journeys, from, journeys, to, how) != 0) return -1;
    keep_names();
    return 0;
}
