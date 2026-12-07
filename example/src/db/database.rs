use seryu::event::Interest;

use crate::db::Acquire;
use crate::db::shared::{Shared, SharedHandle};
use crate::io::IoRegistry;
use crate::pg::Postgres;
use crate::shared::Result;
use crate::task::{Scheduler, TaskId};

pub struct Database {
    shared: SharedHandle,
}

impl Database {
    const fn task_id() -> TaskId {
        TaskId::new_static::<Self>()
    }

    pub fn new(user: &'static str, scheduler: &Scheduler) -> Result<Self> {
        // connection
        let conn = Postgres::connect_default()?;
        IoRegistry::get().add(&conn, Interest::READ | Interest::WRITE, Self::task_id())?;
        let _ = conn.connect()?;

        // shared state
        let shared = Shared::new(Self::task_id(), user, scheduler.clone(), conn);
        let shared = SharedHandle::new(shared);

        Ok(Self { shared })
    }

    pub fn poll(&self) {
        let handle = match Shared::acquire(&self.shared, Self::task_id()) {
            Ok(ok) => ok,
            Err(id) => {
                // connection currently owned by other task
                self.shared.global().schedule(id);
                return;
            }
        };
        match self.shared.local().pop_task() {
            Some(task) => {
                drop(handle);
                // task is enquing to acquire connection
                self.shared.global().schedule(task);
            }
            None => {
                // Connection::new(handle); // connection bookeeping
            }
        }
    }

    pub fn acquire(&self) -> Acquire {
        Acquire::new(self.shared)
    }
}
