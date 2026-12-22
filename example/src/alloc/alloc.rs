use core::ptr::NonNull;

use core_alloc::alloc::{self, Allocator, Layout};

/// Calls [`Allocator::allocate`], initialize the value, and forwards error to [`alloc::handle_alloc_error`].
#[inline]
pub fn alloc<T, A: Allocator>(value: T, alloc: &A) -> NonNull<T> {
    let ptr = alloc_raw(Layout::new::<T>(), alloc).cast::<T>();
    // SAFETY: `ptr` is returned from an allocator
    unsafe { ptr.write(value) };
    ptr
}

/// Calls [`Allocator::allocate`] and forwards error to [`alloc::handle_alloc_error`].
#[inline]
pub fn alloc_raw<A: Allocator>(layout: Layout, alloc: &A) -> NonNull<[u8]> {
    alloc
        .allocate(layout)
        .unwrap_or_else(|_| alloc::handle_alloc_error(layout))
}

/// Calls [`Layout::array`] and forwards error to [`layout_array_overflow`].
#[inline]
pub fn layout_array<T>(len: usize) -> Layout {
    Layout::array::<T>(len).unwrap_or_else(|_| layout_array_overflow(Layout::new::<T>(), len))
}

/// The central place for panicking from array layout calculation overflow.
#[inline(never)]
#[cold]
pub fn layout_array_overflow(layout: Layout, len: usize) -> ! {
    panic!("layout size overflow for array with element of {layout:?} and length of `{len}`",);
}
