use core::mem::MaybeUninit;
use core::task::Poll;
use core::{error, fmt};

use genos::fd::{AsFd, BorrowedFd};
use genos::signal::signalfd::{Siginfo, Signalfd};
use genos::signal::{Signo, Sigset};
use genos::{arch, io, sys};

use crate::os::ReadError;

// ===== Signal =====

pub struct Signal(Signalfd);

impl AsFd for Signal {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

impl Signal {
    /// Creates new [`Signal`] listening to `SIGINT` and `SIGTERM`.
    #[inline]
    pub fn new_term() -> Result<Self, SignalError> {
        Self::new([Signo::INT, Signo::TERM])
    }

    /// Creates new [`Signal`] listening to given signals.
    #[inline]
    pub fn new<S: IntoIterator<Item = Signo>>(signals: S) -> Result<Self, SignalError> {
        let mut sigset = Sigset::new();
        for signal in signals {
            sigset.add(signal);
        }
        sigset.block()?;
        Ok(Self(Signalfd::create(&sigset, Signalfd::CLOEXEC | Signalfd::NONBLOCK)?))
    }

    /// Returns `true` if signal has been received.
    #[inline]
    pub fn poll_read(&self) -> Poll<Result<Siginfo, ReadError>> {
        let mut info = MaybeUninit::<Siginfo>::uninit();
        let buf = unsafe { &mut *info.as_mut_ptr().cast::<[_; size_of::<Siginfo>()]>() };
        match io::read(&self.0, buf) {
            Ok(_) => Poll::Ready(Ok(unsafe { info.assume_init() })),
            Err(err) => match err.code() {
                sys::ErrCode::EAGAIN => Poll::Pending,
                _ => Poll::Ready(Err(err)),
            },
        }
    }
}

// ===== SignalError =====

#[derive(Debug)]
pub enum SignalError {
    Sigprocmask(sys::Error<arch::sys_rt_sigprocmask>),
    Signalfd(sys::Error<arch::sys_signalfd4>),
}

impl From<sys::Error<arch::sys_rt_sigprocmask>> for SignalError {
    #[inline]
    fn from(value: sys::Error<arch::sys_rt_sigprocmask>) -> Self {
        Self::Sigprocmask(value)
    }
}

impl From<sys::Error<arch::sys_signalfd4>> for SignalError {
    #[inline]
    fn from(value: sys::Error<arch::sys_signalfd4>) -> Self {
        Self::Signalfd(value)
    }
}

impl error::Error for SignalError {}

impl fmt::Display for SignalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sigprocmask(e) => e.fmt(f),
            Self::Signalfd(e) => e.fmt(f),
        }
    }
}
