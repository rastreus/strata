use core::alloc::{GlobalAlloc, Layout};
use core::mem::size_of;
use core::ptr::null_mut;

extern "C" {
    fn pd_realloc(ptr: *mut u8, size: usize) -> *mut u8;
    fn pd_panic() -> !;
}

struct PdAlloc;

#[global_allocator]
static ALLOC: PdAlloc = PdAlloc;

unsafe impl GlobalAlloc for PdAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let size = layout.size().max(1);
        if layout.align() <= 8 {
            return pd_realloc(null_mut(), size);
        }
        let extra = layout.align() + size_of::<usize>();
        let raw = pd_realloc(null_mut(), size + extra);
        if raw.is_null() {
            return null_mut();
        }
        let mask = layout.align() - 1;
        let aligned = ((raw as usize + size_of::<usize>() + mask) & !mask) as *mut u8;
        (aligned.cast::<*mut u8>()).sub(1).write(raw);
        aligned
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if ptr.is_null() {
            return;
        }
        let raw = if layout.align() <= 8 {
            ptr
        } else {
            (ptr.cast::<*mut u8>()).sub(1).read()
        };
        pd_realloc(raw, 0);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if layout.align() <= 8 {
            return pd_realloc(ptr, new_size.max(1));
        }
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
