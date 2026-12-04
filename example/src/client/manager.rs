use core::pin::Pin;
use core::task::{self, Context};

use seryu::alloc::{MmapAlloc, Slab};
use seryu::event::Interest;
use seryu::os::Socket;

use crate::client::{Buffer, ClientFuture, ClientId, Handler};
use crate::io::IoRegistry;
use crate::log;
use crate::shared::{self, Result};
use crate::task::TaskId;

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

impl<H: Handler + Clone + Unpin> ClientManager<H> {
    pub fn add(&mut self, socket: Socket) -> Result<()> {
        let id = ClientId::from_idx(self.slab.peek_key());
        let task_id = TaskId::new(id);

        if !self.slab.has_remaining() {
            return shared::error!("clients storage out of capacity");
        }

        IoRegistry::get().add(&socket, Interest::READ | Interest::WRITE, task_id)?;

        let client = ClientFuture::new(socket, self.handler.clone(), Buffer::new());
        let _ = self.slab.insert(client);
        Ok(())
    }

    /// Poll client with given id.
    ///
    /// This may be called on an I/O event.
    pub fn poll(&mut self, id: ClientId) {
        // lookup client future
        let idx = id.to_idx();
        let Some(client) = self.slab.get_mut(idx) else {
            log::error!("clients storage receive dangling id");
            return;
        };

        // SAFETY: slab allocation never move, client will be dropped in place
        let mut client = unsafe { Pin::new_unchecked(client) };

        // poll client future
        let waker = waker(TaskId::new(id));
        let mut cx = Context::from_waker(&waker);
        if client.as_mut().poll(&mut cx).is_pending() {
            return;
        }

        // if poll returns `Ready`, deallocate client future
        let _ = IoRegistry::get().delete(client.socket());
        self.slab.remove_in_place(idx);
    }
}

// ===== Waker =====

fn waker(task_id: TaskId) -> task::Waker {
    static VTABLE: task::RawWakerVTable = {
        fn clone<T>(_: T) -> task::RawWaker {
            todo!()
        }
        fn wake<T>(_: T) {
            todo!()
        }
        task::RawWakerVTable::new(clone, wake, wake, drop)
    };
    unsafe { task::Waker::new(task_id.to_raw() as _, &VTABLE) }
}

impl From<&Context<'_>> for TaskId {
    fn from(value: &Context<'_>) -> Self {
        TaskId::from_raw(value.waker().data() as _)
    }
}
