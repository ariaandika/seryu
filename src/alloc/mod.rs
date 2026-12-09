pub use alloc::{alloc_in, layout_array, layout_array_overflow};
pub use mmap::{MmapAlloc, PAGE_SIZE};
pub use error::OutOfCapacity;
pub use arena::Arena;
pub use slab::Slab;

mod alloc;
mod mmap;
mod error;
mod arena;

pub mod slab;
