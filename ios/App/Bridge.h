#include <stdint.h>
#include <stdbool.h>

typedef struct Journey Journey;
typedef struct {
    uint32_t country, talk, told;
    int32_t x, y;
    float angle;
    uint32_t leaf, crossing;
} DisplayState;

// Single scene, main thread only. Pixels and UTF-8 are borrowed until next call.
typedef struct {
    const uint8_t *bits;
    int count, stride;
    const char *words;
    DisplayState display;
} Picture;

Journey *journey_create(uint32_t seed, bool still, bool sound);
Picture journey_frame(Journey *);
bool journey_tick(Journey *, uint32_t keys, uint32_t held, float turn,
                  uint32_t millis, bool still, bool sound);
void journey_quiet(void);
void journey_destroy(Journey *);
