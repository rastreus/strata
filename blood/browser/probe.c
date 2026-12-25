// Wrapped-allocator probe ABI for blood/browser (never shipped in web/strata.wasm).
// Matches blood/browser/abi.c's exports and counts core + host allocations using the
// same 8-byte aligned + 8-byte header accounting as blood/turns/heap.c and
// perf/playdate/src/heap.rs: ((n + 7) & ~7) + 8.
// Host input scratch buffers allocated via wasm_alloc/wasm_dealloc are excluded from
// the counted totals so only game and host runtime allocations are measured.
#include <stddef.h>
#include <stdint.h>

typedef unsigned int size;
typedef unsigned long long handle;
static handle host;
static const void *view, *events, *save;
static size view_len, events_len;
static size asks, bytes, live, peak;
static int counting = 1;

handle web_handle(void) { return host; }
void web_keep(handle id) { host = id; }
void web_show(const void *v, size n, const void *e, size m) {
    view = v;
    view_len = n;
    events = e;
    events_len = m;
}
void web_save(const void *s, size n) { save = s; }

#define EXPORT(name) __attribute__((export_name(#name)))
EXPORT(game_view_ptr) const void *game_view_ptr(void) { return view; }
EXPORT(game_view_len) size game_view_len(void) { return view_len; }
EXPORT(game_events_ptr) const void *game_events_ptr(void) { return events; }
EXPORT(game_events_len) size game_events_len(void) { return events_len; }
EXPORT(game_save_ptr) const void *game_save_ptr(void) { return save; }

extern void *__real_malloc(size);
extern void __real_free(void *);
extern void *memcpy(void *, const void *, size_t);
extern void *memset(void *, int, size_t);

static size counted(size n) { return ((n + 7u) & ~7u) + 8u; }
static const uint32_t MAGIC = 0x5741534Du;

void *__wrap_malloc(size n) {
    uint32_t *raw = (uint32_t *)__real_malloc(n + 16u);
    if (!raw) return 0;
    raw[0] = n;
    raw[1] = MAGIC;
    raw[2] = (uint32_t)counting;
    if (counting) {
        asks++;
        size c = counted(n);
        bytes += c;
        live += c;
        if (live > peak) peak = live;
    }
    return (void *)(raw + 4);
}

void *__wrap_calloc(size a, size b) {
    size n = a * b;
    void *p = __wrap_malloc(n);
    if (p) memset(p, 0, n);
    return p;
}

void __wrap_free(void *p) {
    if (!p) return;
    uint32_t *raw = (uint32_t *)p - 4;
    if (raw[1] == MAGIC) {
        if (raw[2]) {
            size c = counted(raw[0]);
            live = live >= c ? live - c : 0;
        }
        raw[1] = 0;
        __real_free(raw);
    } else {
        __real_free(p);
    }
}

void *__wrap_realloc(void *p, size n) {
    if (!p) return __wrap_malloc(n);
    uint32_t *raw = (uint32_t *)p - 4;
    size old = raw[1] == MAGIC ? raw[0] : 0;
    void *q = __wrap_malloc(n);
    if (!q) return 0;
    if (old) memcpy(q, p, old < n ? old : n);
    __wrap_free(p);
    return q;
}

int __wrap_posix_memalign(void **out, size align, size n) {
    (void)align;
    void *p = __wrap_malloc(n);
    if (!p) return 12;
    *out = p;
    return 0;
}

extern void *blood_alloc(size, size);
extern void blood_free(void *, size);
EXPORT(wasm_alloc) void *wasm_alloc(size n) {
    int prev = counting;
    counting = 0;
    void *p = blood_alloc(n ? n : 1, 16);
    counting = prev;
    return p;
}
EXPORT(wasm_dealloc) void wasm_dealloc(void *p, size n) {
    int prev = counting;
    counting = 0;
    if (p) blood_free(p, n ? n : 1);
    counting = prev;
}

EXPORT(heap_asks) size heap_asks(void) { return asks; }
EXPORT(heap_bytes) size heap_bytes(void) { return bytes; }
EXPORT(heap_live) size heap_live(void) { return live; }
EXPORT(heap_peak) size heap_peak(void) { return peak; }
EXPORT(heap_reset_step) void heap_reset_step(void) {
    asks = 0;
    bytes = 0;
}
