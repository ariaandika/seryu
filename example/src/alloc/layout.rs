use core::ptr::NonNull;

pub use core_alloc::alloc::Layout;

use crate::alloc::{self, Allocator};

#[inline(never)]
#[cold]
fn layout_array_overflow(layout: Layout, len: usize) -> ! {
    panic!("layout size overflow: `[{layout:?}; {len}]`",);
}

pub struct LayoutBuilder {
    layout: Layout,
}

impl LayoutBuilder {
    pub fn new<T>() -> Self {
        Self { layout: Layout::new::<T>() }
    }

    pub fn array<T>(len: usize) -> Self {
        match Layout::array::<T>(len) {
            Ok(layout) => Self { layout },
            Err(_) => layout_array_overflow(Layout::new::<T>(), len),
        }
    }

    pub fn extend_array<T>(&mut self, len: usize) -> &mut LayoutBuilder {
        let Ok(array) = Layout::array::<T>(len) else {
            layout_array_overflow(Layout::new::<T>(), len)
        };
        match self.layout.extend(array) {
            Ok((layout, _)) => self.layout = layout,
            Err(_) => layout_array_overflow(Layout::new::<T>(), len),
        }
        self
    }

    pub fn build(self) -> Layout {
        self.layout
    }

    pub fn alloc_raw<A: Allocator>(self, alloc: &A) -> NonNull<[u8]> {
        alloc::alloc_raw(self.layout, alloc)
    }
}
