pub use mmap::{MmapAlloc, PAGE_SIZE};
pub use error::OutOfCapacity;
pub use arena::Arena;
pub use slab::Slab;

mod mmap;
mod error;
mod arena;

pub mod slab;
