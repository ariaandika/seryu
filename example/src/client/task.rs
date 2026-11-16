use core::pin::Pin;
use core::task::{Context, Poll};

use genos::fd::{AsFd, BorrowedFd};
use seryu::event::Interest;
use seryu::os::Socket;

use crate::app;
use crate::client::{ClientFuture, Handler, Task};

// ===== ClientTask =====

pub struct ClientTask<H: Handler> {
    future: ClientFuture<H>,
}

impl<H: Handler> ClientTask<H> {
    pub fn new(socket: Socket, handler: H) -> Self {
        Self { future: ClientFuture::new(socket, handler) }
    }
}

impl<H: Handler> ClientTask<H> {
    pub fn execute(mut self: Pin<&mut Self>, event: Interest) -> Poll<()> {
        let me = unsafe { self.as_mut().get_unchecked_mut() };
        let interest = me.future.interest() & event;

        // prevent not interested event
        if !(interest.has(Interest::READ) | interest.has(Interest::WRITE)) {
            return Poll::Pending;
        }

        // unset the emitted event
        me.future
            .set_interest((me.future.interest() & event) ^ event);

        let waker = app::waker(&me.future);
        let mut cx = Context::from_waker(&waker);

        let fut_pin = unsafe { self.map_unchecked_mut(|e| &mut e.future) };
        Future::poll(fut_pin, &mut cx).map(drop)
    }
}

impl<H: Handler> Task for ClientTask<H> {
    fn execute(self: Pin<&mut Self>, interest: Interest) -> Poll<()> {
        Self::execute(self, interest)
    }
}

impl<H: Handler> AsFd for ClientTask<H> {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.future.socket().as_fd()
    }
}
