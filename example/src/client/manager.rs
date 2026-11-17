use core::alloc::Allocator;
use core::mem::{self, MaybeUninit};
use core::pin::Pin;
use core::task::Context;
use core::{hint, ptr};

use seryu::alloc::MmapAlloc;
use seryu::os::Socket;

use crate::app::{self, TaskId};
use crate::client::{Buffer, ClientFuture, Handler};
use crate::shared::Spawner;

const TASKS_CAP: usize = 24;

// ===== ClientManager =====

pub struct ClientManager<H: Handler> {
    clients: Box<[MaybeUninit<Entry<ClientFuture<H>>>; TASKS_CAP], MmapAlloc>,
    len: usize,
    last_id: TaskId,
    handler: H,
}

enum Entry<T> {
    Some(T),
    None(TaskId),
}

impl<H: Handler> Drop for ClientManager<H> {
    fn drop(&mut self) {
        let ptr = self.clients.as_mut_ptr().cast::<Entry<ClientFuture<H>>>();
        // SAFETY: `len` represent initialized entry, `drop_in_place` called in drop implementation
        unsafe { ptr::drop_in_place(ptr::slice_from_raw_parts_mut(ptr, self.len)) };
    }
}

impl<H: Handler> ClientManager<H> {
    pub fn new(handler: H) -> Self {
        Self { clients: box_uninit_array(MmapAlloc), len: 0, last_id: TaskId::from_idx(0), handler }
    }
}

// ===== Public API =====

impl<H: Handler + Clone + Unpin> Spawner for ClientManager<H> {
    fn spawn(&mut self, socket: Socket) {
        let next_id = self.last_id;
        let Some(client) = self.add(socket) else {
            // TODO: grow memory
            eprintln!("clients storage out of capacity");
            return;
        };
        app::GlobalRt
            .poll
            .add(client.socket(), app::EventKind::Client(next_id))
            .expect("failed to add fd");
    }
}

impl<H: Handler + Clone + Unpin> ClientManager<H> {
    /// Poll client with given id.
    ///
    /// This may be called on an I/O event.
    pub fn poll(&mut self, id: TaskId) {
        // lookup client future
        let Some(mut client) = self.get_mut(id) else {
            eprintln!("clients storage receive dangling id");
            return;
        };

        // poll client future
        let waker = app::waker(&*client);
        let mut cx = Context::from_waker(&waker);
        if client.as_mut().poll(&mut cx).is_pending() {
            return;
        }

        // if poll returns `Ready`, deallocate client future
        let _ = app::GlobalRt.poll.delete(client.socket());
        self.remove(id);
    }
}

// ===== Collection Operations =====

impl<H: Handler + Clone + Unpin> ClientManager<H> {
    fn add(&mut self, socket: Socket) -> Option<&ClientFuture<H>> {
        let idx = self.last_id.to_idx();

        let entry = self.clients.get_mut(idx)?;
        let buffer = Buffer::new();
        let new_entry = Entry::Some(ClientFuture::new(socket, self.handler.clone(), buffer));

        if idx == self.len {
            // appending, Entry is not yet initialized
            entry.write(new_entry);

            self.len += 1;
            self.last_id = TaskId::from_idx(self.len);
        } else {
            // SAFETY: recycling slot, Entry is initialized when removing the entry
            let entry = unsafe { entry.assume_init_mut() };

            let Entry::None(next_id) = mem::replace(entry, new_entry) else {
                unreachable!("clients storage corrupted");
            };
            self.last_id = next_id;
        };

        // SAFETY: both branches before this write `new_entry` to `entry`
        unsafe {
            match entry.assume_init_ref() {
                Entry::Some(ok) => Some(ok),
                Entry::None(_) => hint::unreachable_unchecked(),
            }
        }
    }

    fn get_mut(&mut self, id: TaskId) -> Option<Pin<&mut ClientFuture<H>>> {
        let entry = get_within(id.to_idx(), self.len, self.clients.as_mut_slice())?;
        let Entry::Some(task) = entry else {
            return None;
        };
        // SAFETY: here is the only public API to get the pinned reference
        Some(unsafe { Pin::new_unchecked(task) })
    }

    fn remove(&mut self, id: TaskId) {
        let Some(entry) = get_within(id.to_idx(), self.len, self.clients.as_mut_slice()) else {
            return;
        };
        // note that task should not be moved here, part of the safety in `self.get_mut()`
        let Entry::Some(task) = entry else {
            return;
        };
        unsafe {
            // SAFETY: the pointer is from a reference, and the value overwriten right after drop
            ptr::drop_in_place(task);
            // SAFETY: the pointer is from a reference
            ptr::write(entry, Entry::None(self.last_id));
        }
        self.last_id = id;
    }
}

// ===== helper =====

fn get_within<T>(idx: usize, len: usize, entries: &mut [MaybeUninit<T>]) -> Option<&mut T> {
    debug_assert!(len <= entries.len());
    if idx < len {
        // SAFETY: `idx < len <= entries.len()`, and `len` represent initialized entry
        Some(unsafe { entries.get_unchecked_mut(idx).assume_init_mut() })
    } else {
        None
    }
}

fn box_uninit_array<T, A: Allocator, const S: usize>(alloc: A) -> Box<[MaybeUninit<T>; S], A> {
    Box::map(Box::new_uninit_in(alloc), MaybeUninit::transpose)
}
