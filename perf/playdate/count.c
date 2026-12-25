/* Counts instructions as the console's processor would meet them. Unicorn calls this at the
   head of every block it runs. A block's length in instructions is worked out once. */
#include <stddef.h>
#include <stdint.h>

static const uint8_t *code;
static uint32_t base, size;
static uint16_t *lengths; /* by halfword; 0 is not known yet */
uint64_t counted;

void count_from(const uint8_t *image, uint32_t at, uint32_t bytes, uint16_t *room) {
  code = image; base = at; size = bytes; lengths = room; counted = 0;
}

void count_block(void *uc, uint64_t address, uint32_t bytes, void *user) {
  uint32_t from = (uint32_t)address - base;
  if (from >= size) return;
  uint16_t *known = &lengths[from >> 1];
  if (!*known) {
    uint32_t n = 0;
    for (uint32_t at = from; at < from + bytes; n++) /* the first half of a wide one says so */
      at += (code[at + 1] >> 3) >= 0x1d ? 4 : 2;
    *known = (uint16_t)n;
  }
  counted += *known;
}
