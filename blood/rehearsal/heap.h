// Counts the blocks of the heap that the rehearsal has and has not given back, whoever asked for
// them: Blood's lists and text, or the library's. blood/play/build.sh has this read ahead of each
// of the library's C files, so everything here is weak, and one copy of it is kept.
#pragma once
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include "pd_api.h"

__attribute__((weak)) uint32_t strata_blocks;
#define KEPT(before, after) (strata_blocks += ((after) != NULL) - ((before) != NULL))

#if TARGET_PLAYDATE
// All of it comes from the console's own realloc, which is asked for by way of a table. The game is
// given a copy of that table with this in its place.
__attribute__((weak)) PlaydateAPI strata_api;
__attribute__((weak)) struct playdate_sys strata_sys;
__attribute__((weak)) void *(*strata_real)(void *, size_t);
__attribute__((weak)) void *strata_realloc(void *p, size_t n) {
	void *now = strata_real(p, n);
	if (n == 0) now = NULL;
	else if (now == NULL) return NULL;
	KEPT(p, now);
	return now;
}
int strata_shim(PlaydateAPI *pd, PDSystemEvent event, uint32_t arg);
__attribute__((weak)) int eventHandlerShim(PlaydateAPI *pd, PDSystemEvent event, uint32_t arg) {
	if (event == kEventInit) {
		strata_api = *pd;
		strata_sys = *pd->system;
		strata_real = strata_sys.realloc;
		strata_sys.realloc = strata_realloc;
		strata_api.system = &strata_sys;
	}
	return strata_shim(&strata_api, event, arg);
}
#define eventHandlerShim strata_shim
#else
// On the Mac, Blood's runtime takes its blocks from malloc. Ones defined here are found first.
#include <malloc/malloc.h>
__attribute__((weak)) void *malloc(size_t n) {
	void *p = malloc_zone_malloc(malloc_default_zone(), n);
	KEPT(NULL, p);
	return p;
}
__attribute__((weak)) void free(void *p) {
	if (p == NULL) return;
	KEPT(p, NULL);
	malloc_zone_free(malloc_zone_from_ptr(p), p);
}
__attribute__((weak)) void *realloc(void *p, size_t n) {
	if (p == NULL) return malloc(n);
	return malloc_zone_realloc(malloc_zone_from_ptr(p), p, n);
}
__attribute__((weak)) void *calloc(size_t count, size_t size) {
	void *p = malloc_zone_calloc(malloc_default_zone(), count, size);
	KEPT(NULL, p);
	return p;
}
__attribute__((weak)) int posix_memalign(void **out, size_t align, size_t n) {
	*out = malloc_zone_memalign(malloc_default_zone(), align, n);
	KEPT(NULL, *out);
	return *out == NULL ? 12 : 0;
}
#endif

__attribute__((weak)) uint32_t strata_live(void) { return strata_blocks; }
