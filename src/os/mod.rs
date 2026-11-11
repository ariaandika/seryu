pub use genos::signal::Signo;
pub use genos::signal::signalfd::Siginfo;

pub use error::{ReadError, ReadvError, WriteError, WritevError};
pub use socket::{Socket, SocketError};
pub use signal::{Signal, SignalError};

mod error;
mod socket;
mod signal;
