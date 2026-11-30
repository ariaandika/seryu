// ===== public =====

pub use types::ClientId;
pub use handler::{Handler, handler_fn};
pub use manager::ClientManager;

// Types
mod types;

// Abstraction
mod handler;

// Manager
mod manager;

// ===== private =====

use buffer::{BufferHandle, Buffer};
use read::ReadBuf;
use write::Writer;
use future::ClientFuture;

// IO
mod buffer;
mod read;
mod write;

// State
mod future;
