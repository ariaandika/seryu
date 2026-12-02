pub(crate) use error::{Error, Result, error};
pub use global::{AsGlobalId, GlobalId};
pub use crate::task::TaskId; // compatibility

mod error;
mod global;
