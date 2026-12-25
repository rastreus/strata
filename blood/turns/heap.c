/* What the core's Arm build asks of a console, for turns.py and budgets.py to run it without one. The
   heap counts as perf/playdate/src/heap.rs does: how often it is asked, for how much with
   eight bytes each for its own label, and what is held. The console's own is slower inside. */
#include <stddef.h>
#include <stdint.h>

#define ROOM (24u << 20)

struct { uint32_t asks, bytes, live, most; } heap_count;
static uint8_t arena[ROOM] __attribute__((aligned(16)));
static uint32_t next;
static void *kept[128 + 24];

/* The list a size belongs to, and how much is given for it: by sixteens, then by doubles. */
static uint32_t class_of(uint32_t size, uint32_t *given) {
  if (size <= 2048) {
    uint32_t n = size ? (size + 15) / 16 : 1;
    *given = n * 16;
    return n - 1;
  }
  uint32_t bits = 32 - __builtin_clz(size - 1);
  *given = 1u << bits;
  return 128 + bits - 12;
}

static uint32_t counted(uint32_t size) { return ((size + 7) & ~7u) + 8; }

/* Sixteen bytes before every block keep its size. */
void *malloc(size_t size) {
  uint32_t given, list = class_of(size + 16, &given);
  heap_count.asks++;
  heap_count.bytes += counted(size);
  heap_count.live += counted(size);
  if (heap_count.live > heap_count.most) heap_count.most = heap_count.live;
  uint32_t *at = kept[list];
  if (at) {
    kept[list] = *(void **)at;
  } else {
    if (next + given > ROOM) return 0;
    at = (uint32_t *)(arena + next);
    next += given;
  }
  at[0] = size;
  return at + 4;
}

void free(void *block) {
  if (!block) return;
  uint32_t *at = (uint32_t *)block - 4, given, list = class_of(at[0] + 16, &given);
  heap_count.live -= counted(at[0]);
  *(void **)at = kept[list];
  kept[list] = at;
}

void *memcpy(void *restrict to, const void *restrict from, size_t n) {
  uint8_t *t = to;
  const uint8_t *f = from;
  /* This processor reads a word from anywhere. */
  for (; n >= 16; n -= 16, t += 16, f += 16) {
    uint32_t a = ((const uint32_t *)f)[0], b = ((const uint32_t *)f)[1];
    uint32_t c = ((const uint32_t *)f)[2], d = ((const uint32_t *)f)[3];
    ((uint32_t *)t)[0] = a, ((uint32_t *)t)[1] = b, ((uint32_t *)t)[2] = c, ((uint32_t *)t)[3] = d;
  }
  for (; n >= 4; n -= 4, t += 4, f += 4) *(uint32_t *)t = *(const uint32_t *)f;
  while (n--) *t++ = *f++;
  return to;
}

void *memmove(void *to, const void *from, size_t n) {
  uint8_t *t = to;
  const uint8_t *f = from;
  if (t == f || !n) return to;
  if ((uintptr_t)t - (uintptr_t)f >= n && (uintptr_t)f - (uintptr_t)t >= n)
    return memcpy(to, from, n);
  /* An edit can shift the entire rest of a reply by one byte. Neither
     direction of overlap is legal for the restrict-qualified memcpy. */
  if ((uintptr_t)t < (uintptr_t)f) {
    while (n--) *t++ = *f++;
    return to;
  }
  for (; n >= 4; n -= 4) *(uint32_t *)(t + n - 4) = *(const uint32_t *)(f + n - 4);
  while (n--) t[n] = f[n];
  return to;
}

void *memset(void *to, int c, size_t n) {
  uint8_t *t = to;
  uint32_t word = (uint8_t)c * 0x01010101u;
  for (; n >= 4; n -= 4, t += 4) *(uint32_t *)t = word;
  while (n--) *t++ = (uint8_t)c;
  return to;
}

int memcmp(const void *a, const void *b, size_t n) {
  const uint8_t *x = a, *y = b;
  for (; n >= 4 && *(const uint32_t *)x == *(const uint32_t *)y; n -= 4) x += 4, y += 4;
  for (; n; n--, x++, y++) if (*x != *y) return *x - *y;
  return 0;
}

void *memchr(const void *a, int c, size_t n) {
  for (const uint8_t *x = a; n; n--, x++) if (*x == (uint8_t)c) return (void *)x;
  return 0;
}

size_t strlen(const char *s) { size_t n = 0; while (s[n]) n++; return n; }

int strcmp(const char *a, const char *b) {
  while (*a && *a == *b) a++, b++;
  return (uint8_t)*a - (uint8_t)*b;
}

void *calloc(size_t n, size_t size) { void *at = malloc(n * size); return at ? memset(at, 0, n * size) : 0; }

void *realloc(void *block, size_t size) {
  if (!block) return malloc(size);
  uint32_t had = ((uint32_t *)block)[-4];
  void *at = malloc(size);
  if (!at) return 0;
  memcpy(at, block, had < size ? had : size);
  free(block);
  return at;
}

int posix_memalign(void **out, size_t align, size_t size) {
  *out = malloc(size);
  return !*out || align > 16 ? 12 : 0;
}

/* What a shell's desk would do, which is for budgets.py to watch. */
__attribute__((noinline)) void desk_at(uint32_t what) { __asm__ volatile("" :: "r"(what)); }
__attribute__((noinline)) void desk_give(uint32_t what, const uint8_t *bytes, size_t n) {
  __asm__ volatile("" :: "r"(what), "r"(bytes), "r"(n));
}

/* turns.py stops here and says so. */
__attribute__((noinline)) void pdb_trap(void) { for (;;) __asm__ volatile("udf #0"); }

/* The names Arm's own calls go by. */
#define ALSO(name, of) __typeof__(of) name __attribute__((alias(#of)))
ALSO(__aeabi_memcpy, memcpy);
ALSO(__aeabi_memcpy4, memcpy);
ALSO(__aeabi_memcpy8, memcpy);
ALSO(__aeabi_memmove, memmove);
ALSO(__aeabi_memmove4, memmove);
ALSO(__aeabi_memmove8, memmove);
void __aeabi_memset(void *to, size_t n, int c) { memset(to, c, n); }
void __aeabi_memclr(void *to, size_t n) { memset(to, 0, n); }
ALSO(__aeabi_memset4, __aeabi_memset);
ALSO(__aeabi_memset8, __aeabi_memset);
ALSO(__aeabi_memclr4, __aeabi_memclr);
ALSO(__aeabi_memclr8, __aeabi_memclr);
