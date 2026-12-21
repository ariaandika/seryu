pub use core_alloc::alloc::{Allocator, Global, Layout};
pub use seryu::alloc::{alloc_in, layout_array};

pub use shared::Shared;
pub use locked::{Lock, Locked, SharedLock};

pub use statics::BrkAlloc as GlobalAlloc;

// allocators
mod statics;

// pointers
mod shared;
mod locked;
