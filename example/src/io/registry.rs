use core::mem::{self, ManuallyDrop};

use genos::fd::{AsFd, FromRawFd};
use seryu::event::{Epoll, Event, Interest};

use crate::io::event::EventId;
use crate::shared::{Result, error};

// ===== IoRegistry =====

const FD: i32 = 3;

pub struct IoRegistry(ManuallyDrop<Epoll>);

impl IoRegistry {
    pub fn new_strict() -> Result<()> {
        let epoll = Epoll::new()?;
        if epoll.as_raw_fd() != FD {
            return error!("epoll strict initialization failed");
        }
        mem::forget(epoll);
        Ok(())
    }

    pub fn get() -> Self {
        Self(ManuallyDrop::new(unsafe { Epoll::from_raw_fd(FD) }))
    }

    pub fn add<Fd: AsFd>(&self, fd: &Fd, event: Interest, id: EventId) -> Result<()> {
        Ok(self.0.add(fd, event, id)?)
    }

    pub fn delete<Fd: AsFd>(&self, fd: &Fd) -> Result<()> {
        Ok(self.0.delete(fd)?)
    }

    pub fn wait(&self, buf: &mut [mem::MaybeUninit<Event>]) -> Result<usize> {
        match self.0.wait(buf) {
            Ok(ok) => Ok(ok.len()),
            Err(err) if err.code().is_interrupt() => Ok(0),
            Err(err) => Err(err.into()),
        }
    }
}
