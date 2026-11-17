use core::alloc::{AllocError, Allocator, Layout};
use core::ptr::NonNull;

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
    unsafe fn deallocate(&self, ptr: NonNull<u8>, _: Layout) {
        mem::brk(ptr.as_ptr().cast());
    }
}
