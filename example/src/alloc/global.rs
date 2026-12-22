use core_alloc::alloc::{GlobalAlloc, Layout};

// ===== global allocator =====

#[global_allocator]
static GLOBAL: Noop = Noop;

// ===== LocalAlloc =====

struct Noop;

#[expect(unsafe_code, reason = "`GlobalAlloc` is an allocator implementation")]
unsafe impl GlobalAlloc for Noop {
    unsafe fn alloc(&self, _layout: Layout) -> *mut u8 {
        no_global()
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        no_global()
    }
}

fn no_global() -> ! {
    panic!("global allocator is not available")
}
