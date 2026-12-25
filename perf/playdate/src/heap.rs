//! A heap that counts. The console's own is `playdate->system->realloc`, and what that costs
//! inside is not measured here: only how often it is asked, for how much, and what is kept.
use core::alloc::{GlobalAlloc, Layout};
use core::ptr::null_mut;

const ROOM: usize = 24 << 20;
const ASIDE: usize = 1 << 20;
const CLASSES: usize = 128 + 24;

#[repr(C)]
pub struct Count {
    asks: u32,   // how many allocations
    bytes: u32,  // and for how much in all, each with 8 for the heap's own label
    live: u32,   // what is held now
    most: u32,   // and the most that ever was
}
#[no_mangle]
pub static mut HEAP_COUNT: Count = Count { asks: 0, bytes: 0, live: 0, most: 0 };

#[repr(align(16))]
struct Room(#[allow(dead_code)] [u8; ROOM + ASIDE]);
static mut ARENA: Room = Room([0; ROOM + ASIDE]);
static mut NEXT: usize = 0;
static mut NEXT_ASIDE: usize = ROOM;
static mut IS_ASIDE: bool = false;
static mut FREE: [*mut u8; CLASSES] = [null_mut(); CLASSES];

/// What is asked for between `aside(true)` and `aside(false)` is the harness's own.
pub fn aside(on: bool) {
    unsafe {
        IS_ASIDE = on;
        if on {
            NEXT_ASIDE = ROOM;
        }
    }
}

struct Counting;
#[global_allocator]
static HEAP: Counting = Counting;

/// The list a size belongs to, and how much is given for it: by sixteens, then by doubles.
fn class(size: usize) -> (usize, usize) {
    if size <= 2048 {
        let n = size.max(1).div_ceil(16);
        (n - 1, n * 16)
    } else {
        let bits = usize::BITS - (size - 1).leading_zeros();
        (128 + bits as usize - 12, 1 << bits)
    }
}
fn counted(size: usize) -> u32 {
    (size.div_ceil(8) * 8 + 8) as u32
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let base = &raw mut ARENA as *mut u8;
        let (list, given) = class(layout.size());
        if IS_ASIDE {
            NEXT_ASIDE += given;
            return if NEXT_ASIDE > ROOM + ASIDE { null_mut() } else { base.add(NEXT_ASIDE - given) };
        }
        let size = counted(layout.size());
        HEAP_COUNT.asks += 1;
        HEAP_COUNT.bytes += size;
        HEAP_COUNT.live += size;
        HEAP_COUNT.most = HEAP_COUNT.most.max(HEAP_COUNT.live);
        let kept = FREE[list];
        if !kept.is_null() {
            FREE[list] = *(kept as *const *mut u8);
            return kept;
        }
        NEXT += given;
        if NEXT > ROOM { null_mut() } else { base.add(NEXT - given) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        let base = &raw mut ARENA as *mut u8;
        if at >= base.add(ROOM) {
            return;
        }
        HEAP_COUNT.live -= counted(layout.size());
        let (list, _) = class(layout.size());
        *(at as *mut *mut u8) = FREE[list];
        FREE[list] = at;
    }
}
