use core::mem::{self, MaybeUninit};
use core::pin::Pin;
use core::ptr;

use seryu::alloc::MmapAlloc;
use seryu::os::Socket;

use crate::app::TaskId;
use crate::client::{ClientTask, Handler, traits};

const TASKS_CAP: usize = 16;

pub struct Clients<H: Handler> {
    tasks: Box<[MaybeUninit<Entry<ClientTask<H>>>; TASKS_CAP], MmapAlloc>,
    len: usize,
    last_id: TaskId,
    handler: H,
}

impl<H: Handler> Drop for Clients<H> {
    fn drop(&mut self) {
        let ptr = self.tasks.as_mut_ptr().cast::<Entry<ClientTask<H>>>();
        // SAFETY: `len` represent initialized entry, and drop_in_place called in drop implementation
        unsafe { ptr::drop_in_place(ptr::slice_from_raw_parts_mut(ptr, self.len)) };
    }
}

enum Entry<T> {
    Some(T),
    None(TaskId),
}

impl<H: Handler> Clients<H> {
    pub fn new(handler: H) -> Self {
        // prayge to the optimizer that no write should happen :>
        let tasks = Box::new_in([const { MaybeUninit::uninit() }; _], MmapAlloc);
        Self { tasks, len: 0, last_id: TaskId::from_idx(0), handler }
    }
}

impl<H: Handler + Clone + Unpin> traits::Storage for Clients<H> {
    type Task = ClientTask<H>;

    fn peek_id(&self) -> TaskId {
        self.last_id
    }

    fn add(&mut self, socket: Socket) {
        let idx = self.last_id.to_idx();

        let Some(entry) = self.tasks.get_mut(idx) else {
            // TODO: grow memory
            eprintln!("clients storage out of capacity");
            return;
        };

        let new_entry = Entry::Some(ClientTask::new(socket, self.handler.clone()));

        self.last_id = if idx == self.len {
            // appending, Entry is not yet initialized
            entry.write(new_entry);
            self.len += 1;
            TaskId::from_idx(self.len)
        } else {
            // SAFETY: recycling slot, Entry is initialized when removing the entry
            let entry = unsafe { entry.assume_init_mut() };

            match mem::replace(entry, new_entry) {
                Entry::None(next_id) => next_id,
                Entry::Some(_) => panic!("clients storage corrupted"),
            }
        };
    }

    fn get_mut(&mut self, id: TaskId) -> Option<Pin<&mut Self::Task>> {
        let entry = get_within(id.to_idx(), self.len, self.tasks.as_mut_slice())?;
        let Entry::Some(task) = entry else {
            return None;
        };
        // SAFETY: here is the only public API to get the pinned reference
        Some(unsafe { Pin::new_unchecked(task) })
    }

    fn remove(&mut self, id: TaskId) {
        let Some(entry) = get_within(id.to_idx(), self.len, self.tasks.as_mut_slice()) else {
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
