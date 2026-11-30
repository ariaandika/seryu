use core::alloc::{AllocError, Allocator, GlobalAlloc, Layout};
use core::ptr::{self, NonNull};

use genos::mem;

// ===== Brk =====

pub struct Brk;

unsafe impl Allocator for Brk {
    #[inline]
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let og = mem::brk(0 as _);
        let pad = og.align_offset(layout.align());

        let total = layout.size() + pad;
        let res = mem::brk(unsafe { og.add(total) }.as_ptr());

        if res == og {
            return Err(AllocError);
        }
        Ok(unsafe { NonNull::slice_from_raw_parts(og.add(pad).cast(), layout.size()) })
    }

    #[inline]
    unsafe fn deallocate(&self, _ptr: NonNull<u8>, _: Layout) {}
}

unsafe impl GlobalAlloc for Brk {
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
