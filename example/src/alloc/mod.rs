//! Dynamic memory allocation.
pub use core_alloc::alloc::Allocator;

pub use alloc::{alloc, alloc_raw, layout_array};
pub use statics::StaticAlloc;

pub use shared::Shared;
pub use locked::{Lock, Locked, SharedLock};

// allocators
mod alloc;
mod statics;

// pointers
mod shared;
mod locked;

// rust builtins
mod global;
