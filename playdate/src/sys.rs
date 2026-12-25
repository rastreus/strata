use core::alloc::{GlobalAlloc, Layout};
use core::mem::size_of;
use core::ptr::null_mut;

extern "C" {
    fn pd_realloc(ptr: *mut u8, size: usize) -> *mut u8;
    fn pd_panic() -> !;
}

#[cfg(feature = "measure")]
mod stats {
    use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    static LIVE_REQ: AtomicUsize = AtomicUsize::new(0);
    static PEAK_REQ: AtomicUsize = AtomicUsize::new(0);
    static LIVE_HDR: AtomicUsize = AtomicUsize::new(0);
    static PEAK_HDR: AtomicUsize = AtomicUsize::new(0);
    static ALLOCS: AtomicUsize = AtomicUsize::new(0);
    static FREES: AtomicUsize = AtomicUsize::new(0);
    static REALLOCS: AtomicUsize = AtomicUsize::new(0);

    fn hdr(size: usize) -> usize {
        size.div_ceil(8) * 8 + 8
    }

    fn raise(peak: &AtomicUsize, val: usize) {
        let mut cur = peak.load(Relaxed);
        while val > cur {
            match peak.compare_exchange_weak(cur, val, Relaxed, Relaxed) {
                Ok(_) => break,
                Err(next) => cur = next,
            }
        }
    }

    pub fn on_alloc(size: usize) {
        ALLOCS.fetch_add(1, Relaxed);
        let lr = LIVE_REQ.fetch_add(size, Relaxed) + size;
        raise(&PEAK_REQ, lr);
        let h = hdr(size);
        let lh = LIVE_HDR.fetch_add(h, Relaxed) + h;
        raise(&PEAK_HDR, lh);
    }

    pub fn on_free(size: usize) {
        FREES.fetch_add(1, Relaxed);
        LIVE_REQ.fetch_sub(size, Relaxed);
        LIVE_HDR.fetch_sub(hdr(size), Relaxed);
    }

    pub fn on_realloc(old: usize, new: usize) {
        REALLOCS.fetch_add(1, Relaxed);
        if new >= old {
            let d = new - old;
            let lr = LIVE_REQ.fetch_add(d, Relaxed) + d;
            raise(&PEAK_REQ, lr);
        } else {
            LIVE_REQ.fetch_sub(old - new, Relaxed);
        }
        let (ho, hn) = (hdr(old), hdr(new));
        if hn >= ho {
            let d = hn - ho;
            let lh = LIVE_HDR.fetch_add(d, Relaxed) + d;
            raise(&PEAK_HDR, lh);
        } else {
            LIVE_HDR.fetch_sub(ho - hn, Relaxed);
        }
    }

    pub fn snapshot() -> (u32, u32, u32, u32, u32) {
        (
            LIVE_REQ.load(Relaxed) as u32,
            PEAK_REQ.load(Relaxed) as u32,
            LIVE_HDR.load(Relaxed) as u32,
            PEAK_HDR.load(Relaxed) as u32,
            ALLOCS.load(Relaxed) as u32,
        )
    }
}

#[cfg(feature = "measure")]
pub fn mem_stats() -> (u32, u32, u32, u32, u32) {
    stats::snapshot()
}

struct PdAlloc;

#[global_allocator]
static ALLOC: PdAlloc = PdAlloc;

unsafe impl GlobalAlloc for PdAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let size = layout.size().max(1);
        if layout.align() <= 8 {
            let p = pd_realloc(null_mut(), size);
            #[cfg(feature = "measure")]
            if !p.is_null() {
                stats::on_alloc(layout.size());
            }
            return p;
        }
        let extra = layout.align() + size_of::<usize>();
        let raw = pd_realloc(null_mut(), size + extra);
        if raw.is_null() {
            return null_mut();
        }
        #[cfg(feature = "measure")]
        stats::on_alloc(layout.size());
        let mask = layout.align() - 1;
        let aligned = ((raw as usize + size_of::<usize>() + mask) & !mask) as *mut u8;
        (aligned.cast::<*mut u8>()).sub(1).write(raw);
        aligned
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if ptr.is_null() {
            return;
        }
        #[cfg(feature = "measure")]
        stats::on_free(layout.size());
        let raw = if layout.align() <= 8 {
            ptr
        } else {
            (ptr.cast::<*mut u8>()).sub(1).read()
        };
        pd_realloc(raw, 0);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if layout.align() <= 8 {
            let p = pd_realloc(ptr, new_size.max(1));
            #[cfg(feature = "measure")]
            if !p.is_null() {
                stats::on_realloc(layout.size(), new_size);
            }
            return p;
        }
        // Delegates to self.alloc + self.dealloc, which update stats.
        let next = self.alloc(Layout::from_size_align_unchecked(new_size, layout.align()));
        if !next.is_null() {
            core::ptr::copy_nonoverlapping(ptr, next, layout.size().min(new_size));
            self.dealloc(ptr, layout);
        }
        next
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { pd_panic() }
}
