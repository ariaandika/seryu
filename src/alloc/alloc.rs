use core::alloc::{Allocator, Layout};
use core::ptr::NonNull;

use core_alloc::alloc;

/// Calls [`Allocator::allocate`] and forwards error to [`alloc::handle_alloc_error`].
#[inline]
pub fn alloc_in<A: Allocator>(layout: Layout, alloc: &A) -> NonNull<[u8]> {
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
