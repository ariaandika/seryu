use core::alloc::{AllocError, Allocator, GlobalAlloc, Layout};
use core::ptr::{self, NonNull};

use genos::mem::mmap;

pub const PAGE_SIZE: usize = 4096;

// ===== MmapAlloc =====

/// `mmap(2)` based memory allocator.
#[derive(Debug, Clone, Copy)]
pub struct MmapAlloc;

unsafe impl Allocator for MmapAlloc {
    #[inline]
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if layout.align() > PAGE_SIZE {
            return Err(AllocError);
        }
        match mmap::mmap_anon(
            0 as _,
            layout.size(),
            mmap::Prot::READ | mmap::Prot::WRITE,
            mmap::Flags::PRIVATE | mmap::Flags::ANON,
        ) {
            Ok(p) => Ok(NonNull::slice_from_raw_parts(p.cast(), layout.size())),
            Err(_) => Err(AllocError),
        }
    }

    #[inline]
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        unsafe { self.dealloc(ptr.as_ptr(), layout) };
    }

    #[inline]
    fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        // mmap(2) anonymus allocation zeroed the content
        self.allocate(layout)
    }
}

unsafe impl GlobalAlloc for MmapAlloc {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match self.allocate(layout) {
            Ok(p) => p.as_ptr().cast(),
            Err(_) => ptr::null_mut(),
        }
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: caller guarantee deallocation safety
        let _ = unsafe { mmap::munmap(ptr.cast(), layout.size()) };
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // mmap(2) anonymus allocation zeroed the content
        unsafe { self.alloc(layout) }
    }
}
