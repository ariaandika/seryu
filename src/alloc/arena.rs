use core::alloc::{AllocError, Allocator, Layout};
use core::cell::Cell;
use core::fmt;
use core::ptr::NonNull;

pub struct Arena<A: Allocator, const S: usize> {
    buf: NonNull<[u8; S]>,
    off: Cell<usize>,
    alloc: A,
}

impl<A: Allocator, const S: usize> Drop for Arena<A, S> {
    #[inline]
    fn drop(&mut self) {
        unsafe { self.alloc.deallocate(self.buf.cast(), Self::LAYOUT) };
    }
}

impl<A: Allocator, const S: usize> Arena<A, S> {
    const LAYOUT: Layout = Layout::new::<[u8; S]>();

    #[inline]
    pub fn new(alloc: A) -> Result<Self, AllocError> {
        Ok(Self { buf: alloc.allocate(Self::LAYOUT)?.cast(), off: Cell::new(0), alloc })
    }

    fn alloc(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let og = self.buf;
        let pad = og.align_offset(layout.align());
        let total = layout.size() + pad;

        let off = self.off.get() + total;
        if off > S {
            return Err(AllocError);
        }
        self.off.set(off);

        Ok(unsafe { NonNull::slice_from_raw_parts(og.add(pad).cast(), layout.size()) })
    }
}

unsafe impl<A: Allocator, const S: usize> Allocator for Arena<A, S> {
    #[inline]
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        self.alloc(layout)
    }

    #[inline]
    unsafe fn deallocate(&self, _: NonNull<u8>, _: Layout) {}
}

impl<A: Allocator, const S: usize> fmt::Debug for Arena<A, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Arena").finish_non_exhaustive()
    }
}
