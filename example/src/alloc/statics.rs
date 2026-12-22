use core::alloc::{AllocError, Allocator, Layout};
use core::ffi;
use core::ptr::{self, NonNull};

use genos::mem;

#[derive(Debug, Clone, Copy)]
pub struct StaticAlloc;

#[expect(unsafe_code, reason = "`StaticAlloc` is an allocator implementation")]
unsafe impl Allocator for StaticAlloc {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        fn brk(val: usize) -> NonNull<ffi::c_void> {
            // SAFETY: this the only place where `brk` being used
            unsafe { mem::brk(ptr::without_provenance_mut(val)) }
        }

        let current = brk(0);
        let padding = current.align_offset(layout.align());

        let new_brk = current.addr().get() + padding + layout.size();
        let res = brk(new_brk);
        if res == current {
            return Err(AllocError);
        }

        // SAFETY: `brk` returns success, thus `current + padding + layout.size()` is valid
        let aligned = unsafe { current.add(padding) };

        Ok(aligned.cast::<u8>().cast_slice(layout.size()))
    }

    unsafe fn deallocate(&self, _: NonNull<u8>, _: Layout) {}
}
