use core::pin::Pin;
use core::task::Context;

use genos::fd::{AsFd, BorrowedFd};
use seryu::alloc::{MmapAlloc, Slab};
use seryu::event::Interest;
use seryu::os::Socket;

use crate::app::{self, TaskId};
use crate::client::{Buffer, ClientFuture, Handler};
use crate::shared::Spawner;

const TASKS_CAP: usize = 24;

// ===== ClientManager =====

pub struct ClientManager<H: Handler> {
    slab: Slab<ClientFuture<H>, MmapAlloc>,
    handler: H,
}

impl<H: Handler> ClientManager<H> {
    pub fn new(handler: H) -> Self {
        Self { slab: Slab::new(TASKS_CAP, MmapAlloc), handler }
    }
}

// ===== Public API =====

impl<H: Handler + Clone + Unpin> Spawner for ClientManager<H> {
    fn spawn(&mut self, socket: Socket) {
        let fd = unsafe { BorrowedFd::borrow_raw(socket.as_raw_fd()) };
        let client = ClientFuture::new(socket, self.handler.clone(), Buffer::new());

        let Ok(idx) = self.slab.insert(client) else {
            // TODO: grow memory
            eprintln!("clients storage out of capacity");
            return;
        };

        app::GlobalRt
            .poll
            .add(&fd, Interest::READ, app::EventKind::Client(TaskId::from_idx(idx)))
            .expect("failed to add fd");
    }
}

impl<H: Handler + Clone + Unpin> ClientManager<H> {
    /// Poll client with given id.
    ///
    /// This may be called on an I/O event.
    pub fn poll(&mut self, id: TaskId) {
        // lookup client future
        let idx = id.to_idx();
        let Some(client) = self.slab.get_mut(idx) else {
            eprintln!("clients storage receive dangling id");
            return;
        };

        // SAFETY: slab allocation never move, client will be dropped in place
        let mut client = unsafe { Pin::new_unchecked(client) };

        // poll client future
        let waker = app::waker(&*client);
        let mut cx = Context::from_waker(&waker);
        if client.as_mut().poll(&mut cx).is_pending() {
            return;
        }

        // if poll returns `Ready`, deallocate client future
        let _ = app::GlobalRt.poll.delete(client.socket());
        self.slab.remove_in_place(idx);
    }
}
