// The Blood shell without a Playdate: enough of the library's C side for the shell to play on the
// Mac with no window, as fast as it will go. sh blood/play/host.sh builds both.
//
//   rehearsal ASSETS LOG   plays the whole journey, and leaves its log for oracle.mjs
//   cartridge ASSETS SAVES plays by hand, goes on anyhow from each of the browser's saves, and cuts the power at every step of putting away
//
// arm.sh builds the first for the console's processor, from the very code the console gets, and
// arm.py plays it in the emulator.
//
// Pictures are not drawn here but for the country itself, and words only have a width. The disk
// lies in memory. As on the console, a rename will not write over a file, or it does, as the SDK's
// notes have it: both kinds are tried.
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#ifdef __arm__
extern void *calloc(size_t n, size_t size);
extern __attribute__((noreturn)) void pdb_trap(void);
#define assert(what) do { if (!(what)) pdb_trap(); } while (0)
#define WRONG(...) pdb_trap()
#define _exit(n) pdb_trap()
#else
#include <assert.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>
#define WRONG(...) (fprintf(stderr, __VA_ARGS__), exit(1))
#endif

typedef struct { int32_t is_dir; uint32_t size; int32_t year, month, day, hour, minute, second; } pdb_FileStat;
typedef void (*pdb_fn)(void);
extern uint32_t pd_game_size(void);
extern void pd_game_start(void *game);
extern bool pd_game_update(void *game);

#ifdef CARTRIDGE
#include "../../playdate/recovery.h"
#else
#define boundary(op) ((void)0)
#endif

// ---------- The disk ----------

enum { FILES = 12, ROOM = 1 << 20 };
typedef struct { char name[32]; uint32_t size; uint8_t bytes[ROOM]; } file;
typedef struct { file files[FILES]; bool over; } disk;
static disk *data; // shared with the children that lose power
static int left = -1; // steps until the power goes, or none
static struct { const uint8_t *bytes; uint32_t size, at; file *own; bool open; } opened[8];

// What is in the cartridge, which nothing here changes.
#ifdef __arm__
typedef struct { char name[32]; const uint8_t *bytes; uint32_t size; } asset;
static const uint8_t *cart(const char *name, uint32_t *size) {
	for (const asset *a = (const asset *)0x80000000; a->bytes; a++) if (strcmp(a->name, name) == 0) return *size = a->size, a->bytes;
	return NULL;
}
#else
static const char *assets;
static const uint8_t *cart(const char *name, uint32_t *size) {
	static struct { char name[32]; const uint8_t *bytes; uint32_t size; } had[24];
	int i = 0;
	while (had[i].bytes) { if (strcmp(had[i].name, name) == 0) return *size = had[i].size, had[i].bytes; assert(++i < 23); }
	char path[1024];
	struct stat st;
	snprintf(path, sizeof path, "%s/%s", assets, name);
	int f = open(path, O_RDONLY);
	if (f < 0) return NULL;
	fstat(f, &st);
	const void *at = mmap(NULL, (size_t)st.st_size, PROT_READ, MAP_PRIVATE, f, 0);
	assert(at != MAP_FAILED);
	close(f);
	memcpy(had[i].name, name, strlen(name) + 1);
	had[i].bytes = at;
	return *size = had[i].size = (uint32_t)st.st_size, at;
}
#endif

static void step(void) { if (left >= 0 && left-- == 0) _exit(9); }
static file *find(const char *name) {
	for (int i = 0; i < FILES; i++) if (strcmp(data->files[i].name, name) == 0) return &data->files[i];
	return NULL;
}
static void named(char *out, const uint8_t *s, size_t n) { assert(n < 32); memcpy(out, s, n); out[n] = 0; }
#define NAME(z, s, n) char z[32]; named(z, s, n)

uint64_t pdb_files_open(const uint8_t *name, size_t n, uint32_t mode) {
	NAME(z, name, n);
	int k = 0;
	while (opened[k].open) assert(++k < 8);
	memset(&opened[k], 0, sizeof opened[k]);
	if (mode == 1) {
		if ((opened[k].bytes = cart(z, &opened[k].size)) == NULL) return 0;
	} else {
		boundary(mode == 4 ? 'W' : 'O');
		step();
		file *f = find(z);
		if (mode == 4) {
			if (f == NULL) { f = find(""); assert(f); memcpy(f->name, z, n + 1); }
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
int32_t pdb_files_close(uint64_t f) {
	if (opened[f - 1].own) { boundary('C'); step(); }
	opened[f - 1].open = false;
	return 0;
}
int32_t pdb_files_flush(uint64_t f) { return 0; }
int32_t pdb_files_read(uint64_t f, uint8_t *out, size_t n) {
	if (opened[f - 1].own) boundary('L');
	uint32_t has = opened[f - 1].size - opened[f - 1].at;
	if (n > has) n = has;
	memcpy(out, opened[f - 1].bytes + opened[f - 1].at, n);
	opened[f - 1].at += n;
	return (int32_t)n;
}
int32_t pdb_files_write(uint64_t f, const uint8_t *in, size_t n) {
	boundary('D');
	file *o = opened[f - 1].own;
	assert(o->size + n <= ROOM);
	memcpy(o->bytes + o->size, in, n / 2);
	o->size += n / 2;
	boundary('H');
	step(); // half of it has been written
	memcpy(o->bytes + o->size, in + n / 2, n - n / 2);
	o->size += n - n / 2;
	return (int32_t)n;
}
int32_t pdb_files_seek(uint64_t f, int32_t at, uint32_t whence) { opened[f - 1].at = (uint32_t)at; return whence == 0 && (uint32_t)at <= opened[f - 1].size ? 0 : -1; }
int32_t pdb_files_stat(const uint8_t *name, size_t n, pdb_FileStat *out) {
	NAME(z, name, n);
	file *f = find(z);
	if (!strcmp(z, "journey.json")) boundary('S');
	if (f) { out->size = f->size; return 0; }
	return cart(z, &out->size) ? 0 : -1;
}
int32_t pdb_files_unlink(const uint8_t *name, size_t n, bool all) {
	boundary('U');
	step();
	NAME(z, name, n);
	file *f = find(z);
	if (f == NULL) return -1;
	f->name[0] = 0;
	return 0;
}
int32_t pdb_files_rename(const uint8_t *from, size_t fn, const uint8_t *to, size_t tn) {
	step();
	NAME(a, from, fn);
	NAME(b, to, tn);
	if (!strcmp(b, "journey.json") || !strcmp(b, "old.tmp")) boundary(move_op(a));
	file *f = find(a), *t = find(b);
	if (f == NULL || (t != NULL && !data->over)) return -1;
	if (t != NULL) t->name[0] = 0;
	memcpy(f->name, b, tn + 1);
	return 0;
}

// ---------- The screen ----------

static uint8_t frame[12480];
// What the last update did: whether it put the country up, or a creature, how high its paper came, and its words.
static struct { bool country, face; int paper; char words[8192]; size_t n; } shown;
static int wide[0x10000];
static void read_font(void) {
	uint32_t size = 0, i = 0;
	const uint8_t *s = cart("Strata-10.fnt", &size);
	assert(s);
	while (i < size) {
		uint32_t c = 0, n = 1;
		if (size - i > 5 && memcmp(s + i, "space", 5) == 0) { c = ' '; n = 5; }
		else if (s[i] < 0x80) c = s[i];
		else if (s[i] < 0xe0) { c = (s[i] & 31u) << 6 | (s[i + 1] & 63); n = 2; }
		else if (s[i] < 0xf0) { c = (s[i] & 15u) << 12 | (s[i + 1] & 63u) << 6 | (s[i + 2] & 63); n = 3; }
		i += n;
		if (i < size && c > 31 && s[i] == '\t') {
			int w = 0;
			while (s[i] == '\t' || (s[i] >= '0' && s[i] <= '9')) { if (s[i] != '\t') w = w * 10 + s[i] - '0'; i++; }
			wide[c] = w + 1;
		}
		while (i < size && s[i] != '\n') i++;
		i++;
	}
}
int32_t pdb_graphics_text_width(uint64_t font, const uint8_t *s, size_t n, uint32_t encoding, int32_t tracking) {
	int32_t w = 0;
	for (size_t i = 0; i < n;) {
		uint32_t c = s[i++];
		if (c >= 0xe0) { c = (c & 15) << 12 | (s[i] & 63u) << 6 | (s[i + 1] & 63); i += 2; }
		else if (c >= 0xc0) { c = (c & 31) << 6 | (s[i] & 63); i++; }
		if (c != '\n' && wide[c & 0xffff] == 0) WRONG("no glyph for U+%04X\n", c);
		w += wide[c & 0xffff];
	}
	return w;
}
int32_t pdb_graphics_draw_text(const uint8_t *s, size_t n, uint32_t encoding, int32_t x, int32_t y) {
	int32_t w = pdb_graphics_text_width(0, s, n, encoding, 0);
	// Everything said has to fit on the screen.
	if (x < 0 || x + w > 401 || y < 0 || y + 14 > 240) WRONG("words off the screen at %d,%d and %d wide: %.*s\n", x, y, w, (int)n, s);
	if (shown.n + n + 2 < sizeof shown.words) {
		memcpy(shown.words + shown.n, s, n);
		shown.n += n;
		shown.words[shown.n++] = '\n';
		shown.words[shown.n] = 0;
	}
	return w;
}
void pdb_graphics_clear(uint32_t c) { shown.paper = 0; }
/// Who is met stands at 136 on the stage. Paper from before that is behind it.
void pdb_graphics_draw_bitmap(uint64_t b, int32_t x, int32_t y, uint32_t flip) { if (x == 136) { shown.face = true; shown.paper = 240; } }
void pdb_graphics_draw_rect(int32_t x, int32_t y, int32_t w, int32_t h, uint32_t c) {}
void pdb_graphics_fill_ellipse(int32_t x, int32_t y, int32_t w, int32_t h, float a, float b, uint32_t c) {}
void pdb_graphics_fill_rect(int32_t x, int32_t y, int32_t w, int32_t h, uint32_t c) { if (w == 400 && y < shown.paper) shown.paper = y; }
uint64_t pdb_graphics_load_bitmap(const uint8_t *p, size_t n) { return 1; }
uint64_t pdb_graphics_load_font(const uint8_t *p, size_t n) { return 1; }
void pdb_graphics_mark_updated_rows(int32_t a, int32_t b) {}
uint64_t pdb_graphics_new_bitmap(int32_t w, int32_t h, uint32_t c) { return 1; }
uint32_t pdb_graphics_read_frame(uint32_t at, uint8_t *out, size_t n) { memcpy(out, frame + at, n); return (uint32_t)n; }
uint32_t pdb_graphics_write_frame(uint32_t at, const uint8_t *in, size_t n) { assert(at + n <= sizeof frame); memcpy(frame + at, in, n); shown.country = true; return (uint32_t)n; }
uint32_t pdb_graphics_set_draw_mode(uint32_t m) { return 0; }
void pdb_graphics_set_font(uint64_t f) {}
uint32_t pdb_graphics_write_bitmap(uint64_t b, uint32_t at, const uint8_t *in, size_t n) { return (uint32_t)n; }
uint32_t pdb_graphics_write_bitmap_mask(uint64_t b, uint32_t at, const uint8_t *in, size_t n) { return (uint32_t)n; }

// ---------- Sound, the clock and the rest ----------

static uint32_t notes, clock_ms = 1000;
uint32_t pdb_sound_time(void) { return clock_ms * 44; }
uint64_t pdb_synths_envelope(uint64_t s) { return 1; }
uint64_t pdb_synths_new(void) { return 1; }
void pdb_envelopes_set_curvature(uint64_t e, float a) {}
void pdb_synths_play_note(uint64_t s, float hz, float vel, float len, uint32_t when) {
	assert(hz > 20 && hz < 12000 && vel >= 0 && vel <= 1 && len > 0 && len < 12);
	notes++;
}
void pdb_synths_set_attack_time(uint64_t s, float t) {}
void pdb_synths_set_decay_time(uint64_t s, float t) {}
void pdb_synths_set_release_time(uint64_t s, float t) {}
void pdb_synths_set_sustain_level(uint64_t s, float t) {}
void pdb_synths_set_waveform(uint64_t s, uint32_t w) {}
void pdb_synths_stop(uint64_t s) {}
void pdb_display_set_refresh_rate(float r) {}
void pdb_system_log(const uint8_t *m, size_t n) {}
bool pdb_system_reduce_flashing(void) { return false; }
void pdb_system_set_auto_lock_disabled(bool b) {}
uint32_t pdb_system_seconds_since_epoch(uint32_t *ms) { *ms = 7; return 820000000; }
#ifdef __arm__
void pdb_system_reset_elapsed_time(void) {}
float pdb_system_elapsed_time(void) { return 0; }
#else
static struct timespec from;
void pdb_system_reset_elapsed_time(void) { clock_gettime(CLOCK_MONOTONIC, &from); }
float pdb_system_elapsed_time(void) {
	struct timespec now;
	clock_gettime(CLOCK_MONOTONIC, &now);
	return (float)(now.tv_sec - from.tv_sec) + (float)(now.tv_nsec - from.tv_nsec) / 1e9f;
}
#endif

static void *boot(void) {
	memset(opened, 0, sizeof opened);
	void *game = calloc(1, pd_game_size());
	assert(game);
	pd_game_start(game);
	return game;
}

#ifdef CARTRIDGE
extern void pd_game_event(void *game, uint32_t event, uint32_t arg);
static uint64_t globals[64];
static uint32_t pushed, held;
static float turned;
static struct { pdb_fn call; int value; } menu[4];
static int menus;
uint64_t pdb_memory_global(uint32_t slot) { return globals[slot]; }
void pdb_memory_set_global(uint32_t slot, uint64_t v) { globals[slot] = v; }
uint64_t pdb_system_add_menu_item(const uint8_t *t, size_t n, pdb_fn f, uint32_t c) { menu[menus].call = f; return (uint64_t)++menus; }
uint64_t pdb_system_add_checkmark_menu_item(const uint8_t *t, size_t n, int32_t v, pdb_fn f, uint32_t c) { menu[menus].value = v; return (uint64_t)++menus; }
int32_t pdb_system_menu_item_value(uint64_t m) { return menu[m - 1].value; }
void pdb_system_button_state(uint32_t *c, uint32_t *p, uint32_t *r) { *c = held; *p = pushed; *r = 0; pushed = 0; }
float pdb_system_crank_change(void) { float t = turned; turned = 0; return t; }
bool pdb_system_is_crank_docked(void) { return false; }
uint32_t pdb_system_milliseconds(void) { return clock_ms; }

enum { LEFT = 1, RIGHT = 2, UP = 4, DOWN = 8, B = 16, A = 32, LOCK = 2, TERMINATE = 6 };
static bool tick(void *game, uint32_t keys, float turn) {
	pushed = keys; turned = turn; clock_ms += 33;
	typeof(shown) before = shown;
	shown.country = shown.face = false; shown.paper = 240; shown.n = 0; shown.words[0] = 0;
	bool drew = pd_game_update(game);
	if (!drew) shown = before;
	return drew;
}
static void settle(void *game) { for (int i = 0; i < 6; i++) tick(game, 0, 0); }
static void press(void *game, uint32_t key) { tick(game, key, 0); settle(game); }

typedef struct { uint8_t bytes[ROOM]; uint32_t size; } copy;
static void copy_save(copy *to) {
	file *f = find("journey.json");
	assert(f);
	memcpy(to->bytes, f->bytes, f->size);
	to->size = f->size;
}
static bool same(const copy *c) { file *f = find("journey.json"); return f && f->size == c->size && memcmp(f->bytes, c->bytes, c->size) == 0; }

/// Runs a part of the game that the power may be cut in. Says whether it came to its end.
static bool alone(void (*part)(void), int cut) {
	fflush(NULL);
	pid_t child = fork();
	if (child == 0) {
		left = cut;
		part();
		_exit(0);
	}
	int status;
	waitpid(child, &status, 0);
	if (WIFEXITED(status) && WEXITSTATUS(status) == 9) return false;
	if (!WIFEXITED(status) || WEXITSTATUS(status) != 0) { printf("a cut of %d broke the shell: %d\n", cut, status); exit(1); }
	return true;
}
static void *playing;
static void put_away(void) { pd_game_event(playing, TERMINATE, 0); }
/// Starts again, goes on with what there is, and puts it away as it was.
static void reopen(void) {
	menus = 0;
	playing = boot();
	settle(playing);
	press(playing, A);
	put_away();
}

#define HOLDS(what) do { if (!(what)) { printf("line %d: %s\n%s", __LINE__, #what, shown.words); exit(1); } } while (0)
static bool says(const char *words) { return strstr(shown.words, words) != NULL; }

// How high the paper of the talk window comes, and of the country, how many rows go off the top meanwhile.
enum { WINDOW = 155, RAISED = 46 };
/// Somebody is talking, in the window, and what they are talking in is still there over it: the
/// country, with something in it, or the stage with who is met on it. A page of paper is neither.
static bool in_the_world(void) {
	if (shown.paper != WINDOW) return false;
	if (!shown.country) return shown.face;
	int rows = 0;
	for (int y = 0; y < 145; y++) {
		int ink = 0;
		for (int i = 0; i < 50; i++) ink += 8 - __builtin_popcount(frame[y * 52 + i]);
		rows += ink > 4 && ink < 396;
	}
	return rows > 40;
}
static uint8_t *looked; // what a child saw last, for the others

// Two ways to come to the same step. The heading is the shell's, so the saves have to be one.
static void by_buttons(void) { press(playing, RIGHT); press(playing, UP); memcpy(looked, frame, sizeof frame); put_away(); }
static void by_crank(void) {
	for (int i = 0; i < 9; i++) tick(playing, 0, 11);
	settle(playing);
	press(playing, UP);
	if (memcmp(looked, frame, sizeof frame) != 0) WRONG("a step does not bring the head round to the same way\n");
	put_away();
}
/// Left between two ways, by the buttons or the crank, the head floats there, however long. Reaching,
/// saving and the book leave it be, and only a step brings it round.
static void floating(void) {
	uint8_t north[sizeof frame], first[sizeof frame], rest[sizeof frame];
	memcpy(north, frame, sizeof frame);
	tick(playing, RIGHT, 0);
	memcpy(first, frame, sizeof frame);
	settle(playing);
	memcpy(rest, frame, sizeof frame);
	if (memcmp(north, first, sizeof frame) == 0 || memcmp(first, rest, sizeof frame) == 0) WRONG("a turn is not eased\n");
	for (int i = 0; i < 900; i++) if (tick(playing, 0, 0)) WRONG("a floating head is not left alone, after %d updates\n", i);
	press(playing, B);
	press(playing, B);
	if (memcmp(rest, frame, sizeof frame) != 0) WRONG("the book turned her head\n");
	// Two thirds of the way round to where she was turned: by the crank it is 60 degrees back to where she was.
	tick(playing, 0, -60);
	if (memcmp(north, frame, sizeof frame) != 0) WRONG("the head does not rest short of the new way\n");
	tick(playing, 0, 60);
	if (memcmp(rest, frame, sizeof frame) != 0) WRONG("the crank does not come back to where the buttons left her\n");
	// The crank has the whole round, and where it is let go of is where it stays.
	tick(playing, 0, 30);
	uint8_t east[sizeof frame];
	memcpy(east, frame, sizeof frame);
	if (memcmp(rest, east, sizeof frame) == 0 || memcmp(rest, north, sizeof frame) == 0) WRONG("the head does not rest between two ways\n");
	tick(playing, 0, -40);
	memcpy(first, frame, sizeof frame);
	for (int i = 0; i < 900; i++) if (tick(playing, 0, 0)) WRONG("a crank let go of is not left alone, after %d updates\n", i);
	if (memcmp(first, east, sizeof frame) == 0 || memcmp(first, rest, sizeof frame) == 0) WRONG("the crank does not turn the head\n");
	// Back again: north, and short of it from the other side.
	press(playing, LEFT);
	if (memcmp(frame, north, sizeof frame) == 0 || memcmp(frame, rest, sizeof frame) == 0) WRONG("a turn back does not rest between two ways\n");
	press(playing, RIGHT);
	if (memcmp(frame, rest, sizeof frame) != 0) WRONG("the same turn does not come to the same rest\n");
	// Asked to be still she is there at once, and in the same place.
	press(playing, LEFT);
	menu[2].value = 1;
	settle(playing);
	tick(playing, RIGHT, 0);
	if (memcmp(frame, rest, sizeof frame) != 0) WRONG("still, a turn does not come to rest at once\n");
}
static void only_crank(void) {
	for (int i = 0; i < 100; i++) tick(playing, 0, i < 50 ? 17 : -31);
	settle(playing);
	press(playing, B);
	for (int i = 0; i < 100; i++) tick(playing, 0, i < 50 ? 17 : -31);
	press(playing, B);
	put_away();
}

/// The screens and the crank, from a journey just begun. PLAYDATE.md has the table.
static void screens(void) {
	static copy at, other;
	menus = 0;
	playing = boot();
	settle(playing);
	HOLDS(says("Begin") && !says("Continue"));
	press(playing, B);
	HOLDS(says("Begin"));
	press(playing, A);
	settle(playing);
	// Somebody is talking, and the country is still over it. Not one line of paper goes above the window.
	HOLDS(shown.country && in_the_world() && !says("HP "));
	int pages = 0;
	static uint8_t behind[sizeof frame];
	memcpy(behind, frame, sizeof frame);
	// And nothing goes on behind it.
	while (shown.paper == WINDOW && pages++ < 40) { HOLDS(in_the_world() && memcmp(behind, frame, sizeof frame) == 0); press(playing, A); }
	HOLDS(pages > 1 && shown.country && says("HP ") && says("The Doorstep"));
	put_away();
	copy_save(&at);
	alone(only_crank, -1);
	HOLDS(same(&at)); // looking is never told to the game
	alone(by_buttons, -1);
	copy_save(&other);
	HOLDS(!same(&at));
	alone(by_crank, -1);
	HOLDS(same(&other));
	alone(floating, -1);
	// The book, with the crank and with the buttons.
	const char *in[] = { "The shore", "Alone.", "Nothing yet.", "1 / 64" };
	press(playing, B);
	for (int i = 0; i < 9; i++) { HOLDS(says(in[i % 4]) && shown.paper == 0); if (i % 2) press(playing, RIGHT); else { tick(playing, 0, 46); settle(playing); } }
	for (int i = 9; i > 0; i--) { HOLDS(says(in[i % 4])); if (i % 2) press(playing, LEFT); else { tick(playing, 0, -46); settle(playing); } }
	tick(playing, 0, 44); // less than a page
	HOLDS(says("The shore"));
	press(playing, B);
	HOLDS(shown.country && says("HP "));
	put_away();
	HOLDS(same(&at));
	// A reaches the way she looks, whichever way she last stepped. The one with the lamp is north of here.
	const uint32_t there[] = { UP, UP, UP, RIGHT, UP, UP, UP, UP, LEFT };
	for (int i = 0; i < 9; i++) press(playing, there[i]);
	press(playing, LEFT);
	press(playing, A);
	HOLDS(shown.country && says("HP ") && !says("Lophius Geode"));
	press(playing, RIGHT);
	// It speaks where it stands, to the side of a head that floats, and the picture is the very one there was.
	memcpy(behind, frame, sizeof frame);
	press(playing, A);
	HOLDS(shown.country && in_the_world() && says("Lophius Geode"));
	HOLDS(memcmp(behind + RAISED * 52, frame, 52 * (240 - RAISED)) == 0);
	put_away();
	// A save that is not one is left as it is, and said to be.
	file *f = find("journey.json");
	f->bytes[f->size / 2] = 1;
	copy_save(&at);
	menus = 0;
	playing = boot();
	settle(playing);
	HOLDS(says("Continue"));
	press(playing, A);
	HOLDS(says("That journey does not open.") && same(&at));
	menu[0].call();
	settle(playing);
	HOLDS(says("There is no journey yet.") && same(&at));
}

/// A player who presses whatever comes to hand, for the screens the journey does not come to. A trap,
/// a glyph that is not there or words off the screen end it, and so does a save that will not open.
static uint32_t luck;
static uint32_t roll(uint32_t n) { luck ^= luck << 13; luck ^= luck >> 17; luck ^= luck << 5; return luck % n; }
static void anyhow(void) {
	static const char *const chips[] = { "Speak", "Fight", "Act", "Befriend", "Skill", "Item", "Swap", "Flee", "Swap in", "Lead", "Feed", "Use", "In the sanctuary", "HP 0/" };
	enum { CHIPS = sizeof chips / sizeof *chips };
	static uint32_t met[CHIPS];
	static const uint32_t keys[] = { UP, UP, UP, UP, UP, UP, LEFT, RIGHT, RIGHT, DOWN, A, A, A, A, A, B };
	int opened_again = 0, turned_back = 0, on_stage = 0;
	menus = 0;
	playing = boot();
	settle(playing);
	HOLDS(says("Continue"));
	press(playing, A);
	HOLDS(!says("does not open"));
	for (int i = 0; i < 24000; i++) {
		tick(playing, keys[roll(16)], roll(9) == 0 ? (float)roll(120) - 60 : 0);
		for (int k = 0; k < CHIPS; k++) met[k] += says(chips[k]);
		if (shown.paper == WINDOW) { HOLDS(in_the_world()); on_stage += !shown.country; }
		// A talk of more than one page is turned on, and back.
		if (shown.paper == WINDOW && says("\n1/")) {
			press(playing, RIGHT);
			HOLDS(in_the_world() && says("\n2/"));
			press(playing, LEFT);
			HOLDS(in_the_world() && says("\n1/"));
			turned_back++;
		}
		if (i % 6000 != 5999) continue;
		// Away with it, and back. What is opened has to be what was put away.
		static copy was;
		put_away();
		copy_save(&was);
		menus = 0;
		playing = boot();
		settle(playing);
		HOLDS(says("Continue"));
		press(playing, A);
		HOLDS(!says("does not open"));
		put_away();
		HOLDS(same(&was));
		opened_again++;
	}
	HOLDS(turned_back > 0 && on_stage > 0);
	int all = 0;
	for (int k = 0; k < CHIPS; k++) all += met[k] > 0;
	printf("{\"pressed\":24000,\"opened_again\":%d,\"turned_back\":%d,\"spoke_in_battle\":%d,\"met\":%d,\"of\":%d", opened_again, turned_back, on_stage, all, CHIPS);
	for (int k = 0; k < CHIPS; k++) if (!met[k]) printf(",\"not\":\"%s\"", chips[k]);
	printf("}\n");
	fflush(stdout);
}

// A child loses handles and game memory on each cut. Only the disk survives.
// Generate independent byte references by saving two different game positions.
static copy versions[4];
static void power_off(int status) { _exit(status); }

static bool slot_is(const char *name, int expected) {
	file *f = find(name);
	if (expected == EMPTY) return !f;
	const copy *v = &versions[expected == HALF ? NEW_SAVE : expected];
	uint32_t size = v->size / (expected == HALF ? 2 : 1);
	return f && f->size == size && !memcmp(f->bytes, v->bytes, size);
}

static void start_disk(bool replace, enum version initial) {
	for (int i = 0; i < FILES; i++) data->files[i].name[0] = 0;
	data->over = replace;
	if (initial) {
		file *f = &data->files[0];
		strcpy(f->name, "journey.json");
		f->size = versions[initial].size;
		memcpy(f->bytes, versions[initial].bytes, f->size);
	}
}

static void save_retry(void) { press(playing, UP); put_away(); }

static bool run_attempt(attempt a) {
	pid_t child = fork();
	if (child < 0) { perror("fork"); exit(2); }
	if (child == 0) {
		active = a;
		position = 0;
		if (a.write) {
			if (a.write == RETRY) save_retry();
			else put_away();
			if (!same(&versions[a.write])) _exit(2);
		} else {
			menus = 0;
			playing = boot();
			settle(playing);
			if (says("Continue") != (a.want != EMPTY)) _exit(2);
			if (a.want) {
				press(playing, A);
				if (says("does not open") || !same(&versions[a.want])) _exit(2);
			} else if (find("journey.json")) _exit(2);
		}
		boundary('E');
		if (!a.write && a.want) {
			// Verify the loaded game too, without changing the next cut's disk.
			active.ops = NULL;
			data = calloc(1, sizeof *data);
			assert(data);
			menu[0].call(); // Terminate skips an unchanged game.
			settle(playing);
			if (!same(&versions[a.want])) _exit(2);
		}
		_exit(0);
	}
	int status;
	if (waitpid(child, &status, 0) != child) { perror("waitpid"); exit(2); }
	return WIFEXITED(status) && WEXITSTATUS(status) == (a.cut < 0 ? 0 : CUT);
}

static int check_recovery(void) {
	observed = mmap(NULL, TRACE_SIZE, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANON, -1, 0);
	assert(observed != MAP_FAILED);
	playing = boot();
	settle(playing);
	press(playing, A);
	for (int i = 0; i < 40; i++) press(playing, A);
	press(playing, UP);
	alone(put_away, -1);
	copy_save(&versions[PRIOR]);
	press(playing, UP);
	alone(put_away, -1);
	assert(!same(&versions[PRIOR]));
	copy_save(&versions[NEW_SAVE]);
	alone(save_retry, -1);
	assert(!same(&versions[PRIOR]) && !same(&versions[NEW_SAVE]));
	copy_save(&versions[RETRY]);
	return recovery_cases("Blood", false) || recovery_cases("Blood", true);
}

int main(int argc, char **argv) {
	assets = argv[1];
	data = mmap(NULL, sizeof *data, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANON, -1, 0);
	assert(data != MAP_FAILED);
	looked = mmap(NULL, sizeof frame, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANON, -1, 0);
	assert(looked != MAP_FAILED);
	read_font();
	if (argc == 3 && !strcmp(argv[2], "--recovery")) return check_recovery();
	screens();
	// From the browser's own saves, one after another.
	for (uint32_t i = 2; i < (uint32_t)argc; i++) {
		memset(data, 0, sizeof *data);
		data->over = i & 1;
		FILE *f = fopen(argv[i], "rb");
		assert(f);
		strcpy(data->files[0].name, "journey.json");
		data->files[0].size = (uint32_t)fread(data->files[0].bytes, 1, ROOM, f);
		fclose(f);
		luck = i * 2654435761u;
		clock_ms = i * 77777;
		alone(anyhow, -1);
	}
	static copy first, second;
	int cuts = 0, lost = 0;
	for (int over = 0; over < 2; over++) {
		memset(data, 0, sizeof *data);
		data->over = over;
		menus = 0;
		playing = boot();
		settle(playing);
		assert(find("journey.json") == NULL);
		press(playing, A); // Begin
		for (int i = 0; i < 40; i++) press(playing, A);
		press(playing, UP);
		menu[0].call(); // Save, from the system menu
		settle(playing);
		copy_save(&first);
		press(playing, B); // the book, which the game is not told of
		tick(playing, 0, 50);
		press(playing, B);
		press(playing, UP);
		press(playing, UP);
		static disk before;
		before = *data;
		put_away();
		copy_save(&second);
		assert(first.size != second.size || memcmp(first.bytes, second.bytes, first.size) != 0);
		bool whole = false;
		for (int cut = 0; !whole; cut++) {
			*data = before;
			whole = alone(put_away, cut);
			alone(reopen, -1);
			// What is opened again is one of the two, to the byte, and the last one if there was no cut.
			if (!(same(&second) || (!whole && same(&first)))) { lost++; printf("lost: renames %s, cut at step %d\n", over ? "write over" : "will not write over", cut); }
			// And the next save has to work from there.
			alone(put_away, -1);
			if (!same(&second)) { lost++; printf("stuck: cut at step %d\n", cut); }
			cuts += !whole;
		}
		// The little notes beside it go the same way.
		menu[1].value = 0;
		tick(playing, 0, 0);
		file *s = find("settings.txt");
		assert(s && s->size == 13 && memcmp(s->bytes, "quiet moving\n", 13) == 0);
		uint32_t heard = notes;
		press(playing, B);
		press(playing, B);
		assert(notes == heard); // and quiet it is
		menus = 0;
		boot();
		assert(menu[1].value == 0 && menu[2].value == 0);
	}
	printf("{\"cuts\":%d,\"lost\":%d,\"notes\":%u}\n", cuts, lost, notes);
	return lost != 0;
}
#elif defined __arm__
// As the library's runtime.c has them: this processor has none, and one thread runs the game.
uint64_t __atomic_load_8(const volatile void *p, int order) { return *(const volatile uint64_t *)p; }
void __atomic_store_8(volatile void *p, uint64_t v, int order) { *(volatile uint64_t *)p = v; }
bool __atomic_compare_exchange_8(volatile void *p, void *expected, uint64_t v, bool weak, int success, int failure) {
	uint64_t now = __atomic_load_8(p, success);
	if (now != *(uint64_t *)expected) { *(uint64_t *)expected = now; return false; }
	__atomic_store_8(p, v, success);
	return true;
}
uint64_t __atomic_fetch_add_8(volatile void *p, uint64_t v, int order) {
	uint64_t old = __atomic_load_8(p, order);
	__atomic_store_8(p, old + v, order);
	return old;
}

extern struct { uint32_t asks, bytes, live, most; } heap_count;
/// What is held, in bytes: heap.c counts those.
uint32_t strata_live(void) { return heap_count.live; }
void *arm_game, *arm_log;
uint32_t arm_size;
int arm_start(void) {
	static disk memory;
	data = &memory;
	read_font();
	arm_game = boot();
	arm_log = find("rehearsal.log")->bytes;
	return (int)pd_game_size();
}
/// Some updates. Says whether there are more.
int arm_play(int n) {
	while (n-- && find("done") == NULL) pd_game_update(arm_game);
	arm_size = find("rehearsal.log")->size;
	return find("done") == NULL;
}
#else
int main(int argc, char **argv) {
	assets = argv[1];
	data = mmap(NULL, sizeof *data, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANON, -1, 0);
	assert(data != MAP_FAILED);
	read_font();
	void *game = boot();
	long updates = 0;
	while (find("done") == NULL && ++updates < 200000) pd_game_update(game);
	file *log = find("rehearsal.log");
	assert(log);
	FILE *out = fopen(argv[2], "wb");
	fwrite(log->bytes, 1, log->size, out);
	fclose(out);
	printf("{\"updates\":%ld,\"notes\":%u}\n", updates, notes);
	return find("done") == NULL;
}
#endif
