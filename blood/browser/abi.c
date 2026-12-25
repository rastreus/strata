// Instance-local slots. Blood owns all three buffers and refreshes their addresses
// after each write. The loader reads them before the next write to that buffer.
typedef unsigned int size;
typedef unsigned long long handle;
static handle host;
static const void *view, *events, *save;
static size view_len, events_len;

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

extern void *blood_alloc(size, size);
extern void blood_free(void *, size);
EXPORT(wasm_alloc) void *wasm_alloc(size n) { return blood_alloc(n ? n : 1, 16); }
EXPORT(wasm_dealloc) void wasm_dealloc(void *p, size n) {
    if (p) blood_free(p, n ? n : 1);
}
