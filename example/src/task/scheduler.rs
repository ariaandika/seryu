use crate::task::{TaskId, queue};

#[derive(Clone)]
pub struct Scheduler {
    queue: queue::Handle<TaskId>,
}

impl Scheduler {
    pub fn new() -> Self {
        Self { queue: queue::Handle::new() }
    }

    #[expect(unused, reason = "currently no manual wakes")]
    pub fn schedule(&self, task: TaskId) {
        if self.queue.push(task).is_err() {
            panic!("scheduler is out of capacity")
        }
    }

    pub fn pop_task(&self) -> Option<TaskId> {
        self.queue.pop()
    }
}
