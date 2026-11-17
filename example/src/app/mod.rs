//! Application domain.
pub use waker::waker;
pub use event::EventKind;

pub use task::TaskId;
pub use server::Server;
pub use rt::{GlobalRt, Rt};

// ===== trait implementation =====

mod waker;
mod event;

// ===== Tasks =====

mod task;
mod server;
mod rt;
