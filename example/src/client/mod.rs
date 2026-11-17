pub use handler::{Handler, handler_fn};
pub use manager::ClientManager;

use buffer::{BufferHandle, Buffer};
use read::ReadBuf;
use write::Writer;

use future::ClientFuture;

// Abstraction
mod handler;

// IO
mod buffer;
mod read;
mod write;

// State
mod future;

// Manager
mod manager;
