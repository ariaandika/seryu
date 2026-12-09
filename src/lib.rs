//! Server building blocks.
#![no_std]
#![allow(clippy::module_inception, clippy::new_without_default, clippy::len_without_is_empty)]

extern crate alloc as core_alloc;

pub mod alloc;
pub mod cell;
pub mod event;
pub mod mem;
pub mod os;

pub mod async_rt;
pub mod bytes;
mod fmt;
mod matches;

pub mod h1;
pub mod http;

pub mod postgres;
