#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// C layout of phone.blood, shared by the app and the recovery harness.
typedef struct Journey Journey;
typedef struct {
    uint32_t country, talk, told;
    int32_t x, y;
    float angle;
    uint32_t leaf, crossing, title, resume, sightings, bookPage, selection;
} DisplayState;

typedef struct { uint32_t turning; char hour[48]; } Reading;

typedef struct {
    uint32_t number, portrait, friendFlag;
    char layer[64], name[64], temperament[64], distinctive[64], note[512];
} Discovery;

uint32_t phone_size(void);
void phone_start(Journey *, bool, bool);
void phone_begin(Journey *, uint32_t);
bool phone_continue(Journey *, uint32_t);
bool phone_save(Journey *, uint32_t);
void phone_leave(Journey *);
void phone_display(Journey *, DisplayState *);
bool phone_tick(Journey *, uint32_t, uint32_t, float, uint32_t, bool, bool);
void phone_stop(Journey *);
void phone_reading(Journey *, Reading *);
uint32_t phone_cards(const Journey *, Discovery *, size_t);
