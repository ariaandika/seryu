use core::{fmt, result};

use crate::log;

macro_rules! error {
    ($($tt:tt)*) => {
        Err(crate::shared::Error::from(format_args!($($tt)*)))
    };
}

pub(crate) use error;

pub type Result<T, E = Error> = result::Result<T, E>;

#[derive(Debug)]
pub struct Error;

impl<E: fmt::Display> From<E> for Error {
    fn from(value: E) -> Self {
        log::error!("{value}");
        Self
    }
}
