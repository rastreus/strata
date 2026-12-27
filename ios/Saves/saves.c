// The phone's own save code without its screen: phone.blood, store.blood and
// Storage.c as the app has them, on real files. sh ios/saves.sh builds it for the
// simulator, where the app runs, and for the Mac.
//
//   saves ASSETS DIR --refuse|--replace   every history of playdate/recovery.h for one policy
//   saves ASSETS DIR --unread             a journey that is there and cannot be read
//   saves ASSETS DIR OVERWRITE SCRIPT     as host-interchange, for tests/interchange.test.js
//
// Pictures and sound are the doubles of blood/play/interchange.c, whose own disk is
// left out. Each attempt is a process of its own, and only files outlive a cut.
#define pdb_files_open spare_open
#define pdb_files_close spare_close
#define pdb_files_read spare_read
#define pdb_files_write spare_write
#define pdb_files_seek spare_seek
#define pdb_files_stat spare_stat
#define pdb_files_unlink spare_unlink
#define pdb_files_rename spare_rename
#define opened spare_opened
#define main interchange
#include "../../blood/play/interchange.c"
#undef pdb_files_open
#undef pdb_files_close
#undef pdb_files_read
#undef pdb_files_write
#undef pdb_files_seek
#undef pdb_files_stat
#undef pdb_files_unlink
#undef pdb_files_rename
#undef opened
#undef main
#include <TargetConditionals.h>
#include <sys/wait.h>
#include "../../playdate/recovery.h"

// One stat of the journey that fails, though the file is there.
static int failing;
static int faulty_stat(int dir, const char *name, struct stat *st, int flags) {
    if (failing && !strcmp(name, "journey.json")) { failing--; errno = EIO; return -1; }
    return fstatat(dir, name, st, flags);
}
#define STORAGE_TEST
#define fstatat faulty_stat
static bool refusing;
#include "../App/Storage.c"
#undef fstatat

typedef struct { uint32_t country, talk, told; int32_t x, y; float angle; uint32_t leaf, crossing, title, resume, sightings, bookPage, selection; } Display;
extern uint32_t phone_size(void);
extern void phone_start(void *, bool, bool);
extern bool phone_tick(void *, uint32_t, uint32_t, float, uint32_t, bool, bool);
extern bool phone_continue(void *, uint32_t);
extern bool phone_save(void *, uint32_t);
extern void phone_leave(void *);
extern void phone_display(void *, Display *);

static void *playing;
static void ask_save(void) { if (!phone_save(playing, clock_ms)) FAIL("the save failed\n"); }
uint32_t pd_game_size(void) { return phone_size(); }
void pd_game_start(void *game) {
    refusing = !allow_overwrite;
    if (!storage_open(assets_dir, data_dir)) FAIL("no disk at %s\n", data_dir);
    playing = game;
    menu[0].call = ask_save;
    menus = 1;
    phone_start(game, false, true);
}
bool pd_game_update(void *game) {
    uint32_t keys = pushed;
    float turn = turned;
    pushed = 0;
    turned = 0;
    return phone_tick(game, keys, held, turn, clock_ms, false, true);
}
void pd_game_event(void *game, uint32_t event, uint32_t arg) { phone_leave(game); }

static void boot(void) {
    void *game = calloc(1, phone_size());
    assert_ok(game);
    pd_game_start(game);
    settle(game);
}
static bool offers_continue(void) {
    Display d;
    phone_display(playing, &d);
    return d.title && d.resume;
}

// ---------- The slots, read and written around the code under test ----------

typedef struct { uint8_t bytes[1 << 17]; size_t size; } copy;
static copy versions[4];
static const char *slots[] = { "journey.json", "new.tmp", "old.tmp" };

static bool take(const char *name, copy *to) {
    char path[1024];
    data_path(path, sizeof path, name);
    FILE *f = fopen(path, "rb");
    if (!f) { assert_ok(errno == ENOENT); return false; }
    to->size = fread(to->bytes, 1, sizeof to->bytes, f);
    fclose(f);
    return true;
}
static void lay(const char *name, const copy *from) {
    char path[1024];
    data_path(path, sizeof path, name);
    FILE *f = fopen(path, "wb");
    assert_ok(f && fwrite(from->bytes, 1, from->size, f) == from->size && fclose(f) == 0);
}
static bool slot_is(const char *name, int expected) {
    static copy now;
    if (!take(name, &now)) return expected == EMPTY;
    if (expected == EMPTY) return false;
    const copy *v = &versions[expected == HALF ? NEW_SAVE : expected];
    size_t size = v->size / (expected == HALF ? 2 : 1);
    return now.size == size && !memcmp(now.bytes, v->bytes, size);
}
static void start_disk(bool replace, enum version initial) {
    char path[1024];
    for (int i = 0; i < 3; i++) {
        data_path(path, sizeof path, slots[i]);
        assert_ok(unlink(path) == 0 || errno == ENOENT);
    }
    allow_overwrite = replace;
    if (initial) lay("journey.json", &versions[initial]);
}

// ---------- Histories ----------

static void power_off(int status) { _exit(status); }
static void put_away(void) { phone_leave(playing); }
static void save_retry(void) { press(playing, UP); put_away(); }

static int status_of(pid_t child) {
    int status;
    assert_ok(child > 0 && waitpid(child, &status, 0) == child);
    return WIFEXITED(status) ? WEXITSTATUS(status) : -1;
}
static void alone(void (*part)(void)) {
    pid_t child = fork();
    if (child == 0) { part(); _exit(0); }
    assert_ok(status_of(child) == 0);
}

static bool run_attempt(attempt a) {
    pid_t child = fork();
    if (child == 0) {
        refusing = !allow_overwrite;
        active = a;
        position = 0;
        if (a.write) {
            if (a.write == RETRY) save_retry();
            else put_away();
            if (!slot_is("journey.json", a.write)) _exit(2);
        } else {
            boot();
            if (offers_continue() != (a.want != EMPTY) || locked) _exit(2);
            if (a.want) {
                press(playing, A);
                if (offers_continue() || !slot_is("journey.json", a.want)) _exit(2);
            } else if (!slot_is("journey.json", EMPTY)) _exit(2);
        }
        boundary('E');
        if (!a.write && a.want) {
            // And the game that was opened is the one that was saved, by its own
            // word, on another disk: this one is for the next cut.
            active.ops = NULL;
            char aside[1024];
            data_path(aside, sizeof aside, "aside");
            data_dir = aside;
            start_disk(allow_overwrite, EMPTY);
            if (!storage_open(assets_dir, data_dir) || !phone_save(playing, clock_ms) ||
                !slot_is("journey.json", a.want)) _exit(2);
        }
        _exit(0);
    }
    return status_of(child) == (a.cut < 0 ? 0 : CUT);
}

// Faults outside the contract, which takes every call to work. What is wanted is
// that nothing on the disk is changed for them, and that they pass.
static void unread(const char *platform) {
    char path[1024];
    data_path(path, sizeof path, "journey.json");
    for (int replace = 0; replace < 2; replace++) {
        // The stat fails, and an older save is still under the other name.
        start_disk(replace, NEW_SAVE);
        lay("old.tmp", &versions[PRIOR]);
        pid_t child = fork();
        if (child == 0) {
            failing = 1;
            boot();
            assert_ok(storage_locked());
            press(playing, A); // Begin, with nothing better offered
            for (int i = 0; i < 40; i++) press(playing, A);
            put_away();
            _exit(phone_save(playing, clock_ms) ? 1 : 0);
        }
        assert_ok(status_of(child) == 0);
        assert_ok(slot_is("journey.json", NEW_SAVE) && slot_is("old.tmp", PRIOR) && slot_is("new.tmp", EMPTY));

        // The title's Continue asks again. It never begins another journey instead.
        child = fork();
        if (child == 0) {
            failing = 2;
            boot();
            assert_ok(storage_locked() && !offers_continue());
            assert_ok(!phone_continue(playing, clock_ms) && storage_locked());
            Display d;
            phone_display(playing, &d);
            assert_ok(d.title && d.told == 0);
            assert_ok(phone_continue(playing, clock_ms) && !storage_locked());
            _exit(phone_save(playing, clock_ms) ? 0 : 1);
        }
        assert_ok(status_of(child) == 0 && slot_is("journey.json", NEW_SAVE));

        // It can be seen but not opened, as before the phone is first unlocked. Then it can.
        start_disk(replace, NEW_SAVE);
        assert_ok(chmod(path, 0) == 0);
        child = fork();
        if (child == 0) {
            boot();
            assert_ok(offers_continue() && !storage_locked());
            press(playing, A);
            assert_ok(offers_continue() && storage_locked() && says("That journey does not open."));
            assert_ok(chmod(path, 0600) == 0);
            press(playing, A);
            assert_ok(!offers_continue() && !storage_locked());
            _exit(phone_save(playing, clock_ms) ? 0 : 1);
        }
        assert_ok(status_of(child) == 0 && slot_is("journey.json", NEW_SAVE));
        assert_ok(slot_is("old.tmp", EMPTY) && slot_is("new.tmp", EMPTY));
    }
    printf("%s unread journeys: left as they were, and opened later\n", platform);
}

static int recovery(const char *platform, const char *what) {
    char aside[1024];
    data_path(aside, sizeof aside, "aside");
    assert_ok(mkdir(aside, 0700) == 0 || errno == EEXIST);
    observed = mmap(NULL, TRACE_SIZE, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANON, -1, 0);
    assert_ok(observed != MAP_FAILED);
    start_disk(true, EMPTY);
    boot();
    press(playing, A);
    for (int i = 0; i < 40; i++) press(playing, A);
    press(playing, UP);
    alone(put_away);
    assert_ok(take("journey.json", &versions[PRIOR]));
    press(playing, UP);
    alone(put_away);
    assert_ok(!slot_is("journey.json", PRIOR) && take("journey.json", &versions[NEW_SAVE]));
    alone(save_retry);
    assert_ok(!slot_is("journey.json", PRIOR) && !slot_is("journey.json", NEW_SAVE));
    assert_ok(take("journey.json", &versions[RETRY]));
    if (!strcmp(what, "--refuse")) return recovery_cases(platform, false);
    if (!strcmp(what, "--replace")) return recovery_cases(platform, true);
    assert_ok(!strcmp(what, "--unread"));
    unread(platform);
    return 0;
}

int main(int argc, char **argv) {
    setvbuf(stdout, NULL, _IONBF, 0);
    if (argc != 4) return interchange(argc, argv);
    assets_dir = argv[1];
    data_dir = argv[2];
    read_font();
#if TARGET_OS_SIMULATOR
    return recovery("phone (iOS simulator)", argv[3]);
#else
    return recovery("phone (Mac)", argv[3]);
#endif
}
