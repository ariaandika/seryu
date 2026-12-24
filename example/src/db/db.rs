use crate::alloc::{Shared, StaticAlloc};
use crate::cell::RingCell;
use crate::db::{ConnId, OwnedConn, Pool};
use crate::task::{Scheduler, TaskId};

pub type TaskQueue = RingCell<TaskId, StaticAlloc>;

const QUEUE_CAP: usize = 64;

// ===== DbState =====

/// Shared database session states.
pub struct DbState {
    user: Shared<str>,
    queue: TaskQueue,
    pool: Pool,
    task: TaskId,
}

impl DbState {
    pub fn new(user: Shared<str>, task: TaskId) -> Self {
        Self { user, queue: RingCell::new(QUEUE_CAP, StaticAlloc), pool: Pool::new(), task }
    }
}

// ===== SharedDb =====

#[derive(Clone)]
pub struct SharedDb(Shared<DbState>);

impl SharedDb {
    pub fn new(shared: Shared<DbState>) -> Self {
        Self(shared)
    }

    /// Returns the session username.
    pub fn user(&self) -> &str {
        &self.0.user
    }

    pub(super) fn pool(&self) -> &Pool {
        &self.0.pool
    }

    pub fn enque(&self, task: TaskId) {
        if self.0.queue.push_back(task).is_err() {
            panic!("db acquisition queue is out of capacity")
        }
    }

    pub fn deque(&self) -> Option<TaskId> {
        self.0.queue.pop_front()
    }

    pub fn queue_empty(&self) -> bool {
        self.0.queue.is_empty()
    }

    pub fn acquire(&self, scheduler: &Scheduler) -> Option<OwnedConn> {
        // look for idle connection
        if let Some(ok) = self.0.pool.acquire() {
            // there is idle connection
            return Some(ok);
        }
        // if max connection still not hit
        if self.0.pool.can_create_conn() {
            // ask driver task to create one
            scheduler.schedule(self.0.task);
        }
        // then wait for idle connection
        None
    }

    pub fn release(&self, id: ConnId, scheduler: &Scheduler) {
        self.0.pool.release(id);
        if let Some(task) = self.0.queue.pop_front() {
            scheduler.schedule(task);
        }
    }
}
