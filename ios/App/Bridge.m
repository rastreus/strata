#import "Bridge.h"
#import <UIKit/UIKit.h>
#import <CoreText/CoreText.h>

extern uint32_t phone_size(void);
extern void phone_start(Journey *, uint32_t, bool, bool);
extern void phone_display(Journey *, DisplayState *);
extern bool phone_tick(Journey *, uint32_t, uint32_t, float, uint32_t, bool, bool);
extern void phone_stop(Journey *);
extern void audio_reset(void);

// The shared Blood renderer calls these services synchronously. Only resources
// in the read-only Art directory are available. No journey files or SDK runtime.
static NSString *resource(const char *p, size_t n) {
    NSString *name = [[NSString alloc] initWithBytes:p length:n encoding:NSUTF8StringEncoding];
    return [NSBundle.mainBundle.resourcePath stringByAppendingPathComponent:
            [@"Art" stringByAppendingPathComponent:name]];
}

typedef struct { int32_t directory; uint32_t size; int32_t date[6]; } FileInfo;
int32_t pdb_files_stat(const char *p, size_t n, FileInfo *info) {
    NSDictionary *attributes = [NSFileManager.defaultManager attributesOfItemAtPath:resource(p,n) error:nil];
    info->size = (uint32_t)attributes.fileSize;
    return attributes ? 0 : -1;
}
uint64_t pdb_files_open(const char *p, size_t n, uint64_t mode) {
    return mode == 1 ? (uintptr_t)fopen(resource(p,n).fileSystemRepresentation, "rb") : 0;
}
int32_t pdb_files_read(uint64_t f, void *out, size_t n) { return (int32_t)fread(out, 1, n, (FILE *)f); }
int32_t pdb_files_seek(uint64_t f, int32_t offset, uint32_t origin) { return fseek((FILE *)f, offset, SEEK_SET); }
int32_t pdb_files_close(uint64_t f) { return fclose((FILE *)f); }
bool pdb_system_reduce_flashing(void) { return UIAccessibilityIsReduceMotionEnabled(); }
uint32_t pdb_system_seconds_since_epoch(uint32_t *ms) {
    double t = NSDate.date.timeIntervalSince1970;
    *ms = (t - floor(t)) * 1000;
    return (uint32_t)t;
}

static uint8_t bits[240 * 52];
static NSMutableString *words;
static uint32_t mode;
static void dot(int x, int y, uint64_t color) {
    if ((unsigned)x >= 400 || (unsigned)y >= 240) return;
    static const int threshold[] = {0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5};
    bool white = color == 1 || color > 256 + threshold[4*(y%4) + x%4];
    uint8_t *byte = bits + y*52 + x/8, mask = 128 >> (x%8);
    if (white) *byte |= mask;
    else *byte &= ~mask;
}

uint32_t pdb_graphics_write_frame(uint32_t at, const void *src, size_t n) {
    if (at > sizeof bits || n > sizeof bits - at) abort();
    memcpy(bits + at, src, n);
    return (uint32_t)n;
}
void pdb_graphics_clear(uint64_t c) { memset(bits, c ? 255 : 0, sizeof bits); }
void pdb_graphics_fill_rect(int x, int y, int w, int h, uint64_t c) {
    for (int j=0; j<h; j++) for (int i=0; i<w; i++) dot(x+i,y+j,c);
}
void pdb_graphics_draw_rect(int x, int y, int w, int h, uint64_t c) {
    pdb_graphics_fill_rect(x,y,w,1,c);
    pdb_graphics_fill_rect(x,y+h-1,w,1,c);
    pdb_graphics_fill_rect(x,y,1,h,c);
    pdb_graphics_fill_rect(x+w-1,y,1,h,c);
}
void pdb_graphics_fill_ellipse(int x,int y,int w,int h,float a,float b,uint64_t c) {
    for (int j=0; j<h; j++) for (int i=0; i<w; i++) {
        double dx = (2.0*i+1)/w-1, dy = (2.0*j+1)/h-1;
        if (dx*dx + dy*dy <= 1) dot(x+i,y+j,c);
    }
}
void pdb_graphics_mark_updated_rows(int a, int b) {}
uint32_t pdb_graphics_set_draw_mode(uint32_t m) { uint32_t old = mode; mode = m; return old; }

// The three portrait slots are allocated once by Held. The title is native.
typedef struct { int side; uint8_t ink[2048], mask[2048]; } Portrait;
static Portrait faces[3];
static int used;
uint64_t pdb_graphics_load_bitmap(const char *p, size_t n) { return 0; }
uint64_t pdb_graphics_new_bitmap(int w,int h,uint64_t c) {
    if (used >= 3 || w != h || (w != 128 && w != 64)) abort();
    faces[used].side = w;
    return (uintptr_t)&faces[used++];
}
uint32_t pdb_graphics_write_bitmap(uint64_t b,uint32_t at,const void *p,size_t n) {
    if (at || n > sizeof faces[0].ink) abort();
    memcpy(((Portrait *)b)->ink,p,n);
    return (uint32_t)n;
}
uint32_t pdb_graphics_write_bitmap_mask(uint64_t b,uint32_t at,const void *p,size_t n) {
    if (at || n > sizeof faces[0].mask) abort();
    memcpy(((Portrait *)b)->mask,p,n);
    return (uint32_t)n;
}
void pdb_graphics_draw_bitmap(uint64_t b,int x,int y,uint32_t flip) {
    Portrait *face = (Portrait *)b;
    for (int i=0; i<face->side*face->side; i++) {
        int mask = 128 >> (i%8);
        if (face->mask[i/8] & mask)
            dot(x+i%face->side,y+i/face->side,(face->ink[i/8] & mask) != 0);
    }
}

// Core Text measures and rasterizes the same line. Threshold the coverage
// before composition so even the letters have only two possible colors.
uint64_t pdb_graphics_load_font(const char *p,size_t n) { return 1; }
void pdb_graphics_set_font(uint64_t f) {}
static int line(const char *p,size_t n,int x,int y,bool draw) {
    if (!n) return 0;
    NSString *s = [[NSString alloc] initWithBytes:p length:n encoding:NSUTF8StringEncoding];
    NSDictionary *style = @{NSFontAttributeName:[UIFont systemFontOfSize:12 weight:UIFontWeightSemibold],
                            NSForegroundColorAttributeName:UIColor.whiteColor};
    NSAttributedString *text = [[NSAttributedString alloc] initWithString:s attributes:style];
    CTLineRef line = CTLineCreateWithAttributedString((__bridge CFAttributedStringRef)text);
    int width = (int)ceil(CTLineGetTypographicBounds(line,NULL,NULL,NULL));
    if (draw) {
        [words appendFormat:@"%@\n", s];
        uint8_t pixels[14][400] = {0};
        CGColorSpaceRef gray = CGColorSpaceCreateDeviceGray();
        CGContextRef ctx = CGBitmapContextCreate(pixels,400,14,8,400,gray,(CGBitmapInfo)kCGImageAlphaNone);
        CGContextSetTextPosition(ctx,0,3);
        CTLineDraw(line,ctx);
        CGContextRelease(ctx);
        CGColorSpaceRelease(gray);
        for (int j=0; j<14; j++) for (int i=0; i<MIN(width+1,400); i++)
            if (pixels[j][i] >= 108) dot(x+i,y+j,mode == 3);
    }
    CFRelease(line);
    return width;
}
int pdb_graphics_text_width(uint64_t f,const char *p,size_t n,int enc,int track) { return line(p,n,0,0,false); }
int pdb_graphics_draw_text(const char *p,size_t n,int enc,int x,int y) { return line(p,n,x,y,true); }

Journey *journey_create(uint32_t seed,bool still,bool sound) {
    Journey *game = calloc(1,phone_size());
    if (!game || words) abort();
    words = [NSMutableString new];
    used = mode = 0;
    pdb_graphics_clear(1);
    phone_start(game,seed,still,sound);
    return game;
}
bool journey_tick(Journey *game,uint32_t keys,uint32_t held,float turn,uint32_t ms,bool still,bool sound) {
    [words setString:@""];
    return phone_tick(game,keys,held,turn,ms,still,sound);
}
Picture journey_frame(Journey *game) {
    Picture p = {bits,sizeof bits,52,words.UTF8String};
    phone_display(game,&p.display);
    return p;
}
void journey_destroy(Journey *game) {
    phone_stop(game);
    free(game);
    words = nil;
    audio_reset();
}
