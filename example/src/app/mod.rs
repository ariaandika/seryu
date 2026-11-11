//! Application domain.
pub use alloc::Brk;
pub use handler::AsyncHandler;

pub use waker::waker;
pub use event::EventKind;

pub use task::TaskId;
pub use server::Server;
pub use rt::{GlobalRt, Rt};

// ===== OS =====

mod alloc;

// ===== trait implementation =====

mod handler;
mod waker;
mod event;

// ===== Tasks =====

mod task;
mod server;
mod rt;
