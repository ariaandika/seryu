use core::alloc::{AllocError, Allocator, GlobalAlloc, Layout};
use core::ffi;
use core::ptr::{self, NonNull};

use genos::mem;

// ===== StaticAlloc =====

fn brk(val: *mut ffi::c_void) -> NonNull<ffi::c_void> {
    // SAFETY: this the only place where `brk` being used
    unsafe { mem::brk(val) }
}

#[derive(Debug, Clone, Copy)]
pub struct BrkAlloc;

impl BrkAlloc {
    pub const fn new_global() -> Self {
        Self
    }
}

#[expect(unsafe_code, reason = "impl Allocator for StaticAlloc")]
unsafe impl Allocator for BrkAlloc {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let og = brk(ptr::null_mut());
        let pad = og.align_offset(layout.align());

        let total = layout.size() + pad;
        let res = brk(unsafe { og.add(total) }.as_ptr());

        if res == og {
            return Err(AllocError);
        }
        Ok(unsafe { og.add(pad).cast().cast_slice(layout.size()) })
    }

    unsafe fn deallocate(&self, _: NonNull<u8>, _: Layout) {}
}

#[expect(unsafe_code, reason = "impl GlobalAlloc for StaticAlloc")]
unsafe impl GlobalAlloc for BrkAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match Self::allocate(self, layout) {
            Ok(ok) => ok.as_ptr().cast(),
            Err(_) => ptr::null_mut(),
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if let Some(ptr) = NonNull::new(ptr) {
            unsafe { Self::deallocate(self, ptr, layout) };
        }
    }
}
