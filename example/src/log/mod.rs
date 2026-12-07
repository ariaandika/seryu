#[cfg_attr(test, expect(unused))]
pub use log::{Stdout, print_panic};
pub(crate) use log::{error, info};

use buf::Buffer;

mod buf;
mod log;
