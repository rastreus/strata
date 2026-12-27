#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include "Storage.h"

typedef struct Journey Journey;
typedef struct {
    uint32_t country, talk, told;
    int32_t x, y;
    float angle;
    uint32_t leaf, crossing, title, resume, sightings, bookPage, selection;
} DisplayState;

typedef struct { uint32_t turning; char hour[48]; } Reading;
void phone_reading(Journey *, Reading *);

// Single scene, main thread only. Pixels and UTF-8 are borrowed until next call.
typedef struct {
    const uint8_t *bits;
    int count, stride;
    const char *words;
    DisplayState display;
} Picture;

// At the title. Asks the disk whether there is a journey to go on with.
Journey *journey_create(bool still, bool sound);
void journey_begin(Journey *, uint32_t seed);
// Says whether the journey on the disk is the one on the screen now.
bool journey_continue(Journey *, uint32_t millis);
// Says whether the journey is on the disk.
bool journey_save(Journey *, uint32_t millis);
void journey_leave(Journey *);
Picture journey_frame(Journey *);
bool journey_tick(Journey *, uint32_t keys, uint32_t held, float turn,
                  uint32_t millis, bool still, bool sound);
void journey_quiet(void);
void journey_destroy(Journey *);

typedef struct {
    uint32_t number, portrait, friendFlag;
    char layer[64], name[64], temperament[64], distinctive[64], note[512];
} Discovery;
uint32_t journey_cards(Journey *, Discovery *, uint32_t capacity);

// The game's surface: ios/Surface over BloodKit, a Blood library of its own. Main thread only.
// It takes a CAMetalLayer and retains it. 0 if there is no Metal.
uint64_t surface_open(void *layer);
// Copies a whole frame, and shows it once `surface_show` has given the layer a size.
bool surface_draw(uint64_t, const uint8_t *bits, size_t count);
// Shows the newest frame at so many pixels of the screen to one of the game's.
bool surface_show(uint64_t, uint32_t scale);
// Waits for the GPU, copies back what it read last, and counts the frames it could not finish.
uint64_t surface_read(uint64_t, uint8_t *bits, size_t count);
void surface_close(uint64_t);

#ifdef STRATA_PROBE
unsigned probe_scheduled(void);
void probe_arm(void);
const uint8_t *probe_country(void);
#endif
