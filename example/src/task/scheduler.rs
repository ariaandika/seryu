use crate::alloc::StaticAlloc;
use crate::cell::RingRc;
use crate::task::TaskId;

#[derive(Clone)]
pub struct Scheduler {
    queue: RingRc<TaskId, StaticAlloc>,
}

impl Scheduler {
    pub fn new() -> Self {
        Self { queue: RingRc::new(32, StaticAlloc) }
    }

    pub fn schedule(&self, task: TaskId) {
        if self.queue.push_back(task).is_err() {
            panic!("scheduler is out of capacity")
        }
    }

    pub fn pop_task(&self) -> Option<TaskId> {
        self.queue.pop_front()
    }
}
