use core_alloc::alloc::{Allocator, Global};

use crate::task::{TaskId, queue};

#[derive(Clone)]
pub struct Scheduler<A: Allocator = Global> {
    queue: queue::Handle<TaskId, A>,
}

impl Scheduler {
    pub fn new() -> Self {
        Self::new_in(Global)
    }
}

impl<A: Allocator> Scheduler<A> {
    pub fn new_in(alloc: A) -> Self {
        Self { queue: queue::Handle::new(alloc) }
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn schedule(&self, task: TaskId) {
        if self.queue.push(task).is_err() {
            panic!("scheduler is out of capacity")
        }
    }

    pub fn pop_task(&self) -> Option<TaskId> {
        self.queue.pop()
    }
}
