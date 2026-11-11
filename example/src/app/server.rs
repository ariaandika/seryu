use core::task::Poll;

use genos::fd::{AsFd, BorrowedFd};
use seryu::os::Socket;

use crate::shared::{Error, Spawner};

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
    pub fn new(addr: [u8; 4], port: u16) -> Result<Self, Error> {
        Ok(Self { listener: Socket::bind_tcp(addr, port)? })
    }
}

// ===== Server Listener =====

impl Server {
    pub fn execute<S: Spawner>(&mut self, mut spawner: S) {
        loop {
            match self.listener.poll_accept() {
                Poll::Ready(Ok(socket)) => spawner.spawn(socket),
                Poll::Ready(Err(err)) => {
                    eprintln!("{err}");
                    break;
                }
                Poll::Pending => break,
            }
        }
    }
}
