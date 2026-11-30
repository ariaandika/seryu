use core::task::Poll;

use genos::fd::{AsFd, BorrowedFd};
use seryu::event::Interest;
use seryu::os::Socket;

use crate::io::{EventId, IoRegistry};
use crate::shared::Result;

// ===== ServerTask =====

pub struct Server {
    listener: Socket,
}

impl AsFd for Server {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.listener.as_fd()
    }
}

impl Server {
    pub fn new(addr: [u8; 4], port: u16) -> Result<Self> {
        let listener = Socket::bind_tcp(addr, port)?;
        IoRegistry::get().add(&listener, Interest::READ, EventId::new::<Self>(0))?;
        Ok(Self { listener })
    }
}

// ===== Server Listener =====

impl Server {
    pub fn poll(&self) -> Result<Option<Socket>> {
        match self.listener.poll_accept() {
            Poll::Ready(Ok(socket)) => Ok(Some(socket)),
            Poll::Ready(Err(err)) => Err(err.into()),
            Poll::Pending => Ok(None),
        }
    }
}
