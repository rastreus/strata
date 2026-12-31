// Two walks on the Doorstep as the Playdate cartridge draws them, one picture to an update, for
// the film. It is the gate's host, blood/play/host.c, around the cartridge's own code.
//
//   console ASSETS OUT_DIR     leaves meet.pbm and road.pbm, 400x240 pictures end to end
//
// The host draws the country and leaves the words out, so a walk stops as somebody speaks: that
// picture is the console's own, web/on-playdate.png.
#define CARTRIDGE
#define main gate_main
#include "../../blood/play/host.c"
#undef main

static FILE *film;
static void shoot(uint32_t key, int updates) {
	for (int i = 0; i < updates; i++) {
		tick(playing, i ? 0 : key, 0);
		fprintf(film, "P4\n400 240\n");
		for (int y = 0; y < 240; y++) for (int x = 0; x < 50; x++) fputc(frame[y * 52 + x] ^ 255, film); // a set bit is paper here, and ink there
	}
}
static void open_film(const char *dir, const char *name) {
	char path[1024];
	snprintf(path, sizeof path, "%s/%s", dir, name);
	film = fopen(path, "wb");
	assert(film);
}

int main(int argc, char **argv) {
	assert(argc == 3);
	assets = argv[1];
	data = mmap(NULL, sizeof *data, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANON, -1, 0);
	assert(data != MAP_FAILED);
	read_font();
	playing = boot();
	settle(playing);
	press(playing, A); // Begin
	for (int i = 0; i < 40; i++) press(playing, A); // the boat
	// A beat of the film is fifteen updates.
	press(playing, UP);
	press(playing, UP);
	press(playing, RIGHT);
	press(playing, UP);
	press(playing, UP);
	open_film(argv[2], "meet.pbm");
	shoot(0, 1);
	shoot(UP, 8);
	shoot(UP, 7);
	shoot(LEFT, 15);
	shoot(UP, 15);
	fclose(film);
	press(playing, UP);
	HOLDS(says("Somebody round is sitting"));
	press(playing, A);
	HOLDS(says("You walked straight into me"));
	for (int i = 0; i < 12; i++) press(playing, A);
	open_film(argv[2], "road.pbm");
	shoot(0, 15);
	for (int i = 0; i < 4; i++) shoot(UP, 15);
	shoot(0, 75);
	fclose(film);
	return 0;
}
