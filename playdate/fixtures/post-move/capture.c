// Link the normal Rust static library. One process per Continue, no SDK.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

extern int update(void *);
static uint8_t disk[65536], frame[52 * 240];
static uint32_t size, key;
static int presentations;

uint32_t poll_input(float *delta, int *reduced) {
    *delta = 0;
    *reduced = 1;
    return key;
}

int restore(uint8_t *dst, uint32_t len) {
    if (dst) {
        assert(len == size);
        memcpy(dst, disk, size);
    }
    return size;
}

int store(const uint8_t *src, uint32_t len) {
    assert(len && len <= sizeof disk);
    memcpy(disk, src, len);
    size = len;
    return 1;
}

void present(const uint8_t *src) {
    memcpy(frame, src, sizeof frame);
    presentations++;
}

// No text, portraits or windows on a step. Only the trailing Save has a notice.
void paper(void) { abort(); }
void portrait(const uint32_t *p, int n, int x, int y) { abort(); }
void raise_country(void) { abort(); }
int talk_lines(const uint8_t *s, size_t n) { abort(); }
void talk_page(const uint8_t *s, size_t n, int page) { abort(); }
void talk_window(const uint8_t *s, size_t n, const uint8_t *m, size_t len) { abort(); }
void banner(void) { assert(key == 64); }
void words(const uint8_t *s, size_t n, int x, int y, int w, int h) { assert(key == 64); }

int main(int argc, char **argv) {
    assert(argc == 2 && argv[1][0] == 'A');
    size = fread(disk, 1, sizeof disk, stdin);
    assert(size && feof(stdin));
    for (const char *p = argv[1]; *p; p++) {
        const char *keys = "LRUDBA";
        const char *at = strchr(keys, *p);
        assert(at);
        key = 1u << (at - keys);
        presentations = 0;
        assert(update(NULL) == 1 && presentations == 1);
    }
    assert(fwrite(frame, 1, sizeof frame, stdout) == sizeof frame);
    key = 64;
    size = 0;
    assert(update(NULL) == 1 && size);
    assert(fwrite(disk, 1, size, stdout) == size);
}
