#include <stdint.h>
#include <stdbool.h>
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

#ifdef STRATA_PROBE
unsigned probe_scheduled(void);
void probe_arm(void);
const uint8_t *probe_country(void);
#endif
