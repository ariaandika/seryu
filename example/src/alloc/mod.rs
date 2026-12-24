//! Dynamic memory allocation.
//!
//! This crate does not use rust [`GlobalAlloc`][core::alloc::GlobalAlloc] API.
//!
//! This module provide the following allocators:
//!
//! * [`StaticAlloc`], simmilar to [`core::alloc::StaticAllocator`]
//!
//! This module also provide utility types:
//!
//! * [`Shared`], `Shared<T>` is equivalent to `&'static T`
//! * [`Locked`], a [`RefCell`] without lifetime bounded lock guard
//!
//! [`RefCell`]: core::cell::RefCell
pub use core_alloc::alloc::Allocator;

pub use alloc::{alloc, alloc_raw};
pub use layout::LayoutBuilder;
pub use statics::StaticAlloc;

pub use shared::Shared;
pub use locked::{Lock, Locked, SharedLock};

// allocators
mod alloc;
mod layout;
mod statics;

// pointers
mod shared;
mod locked;

// rust builtins
mod global;
