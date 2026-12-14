use seryu::event::Interest;

use crate::db::Acquire;
use crate::db::shared::{Shared, SharedHandle};
use crate::io::IoRegistry;
use crate::pg::Postgres;
use crate::shared::Result;
use crate::task::{Context, TaskId};

pub struct Database {
    shared: SharedHandle,
}

impl Database {
    const fn task_id() -> TaskId {
        TaskId::new_static::<Self>()
    }

    pub fn new(user: &'static str) -> Result<Self> {
        // connection
        let conn = Postgres::connect_default()?;
        IoRegistry::get().add(&conn, Interest::READ | Interest::WRITE, Self::task_id())?;
        let _ = conn.connect()?;

        // shared state
        let shared = Shared::new(Self::task_id(), user, conn);
        let shared = SharedHandle::new(shared);

        Ok(Self { shared })
    }

    pub fn poll(&self, cx: &mut Context) {
        let handle = match Shared::acquire(&self.shared, Self::task_id()) {
            Ok(ok) => ok,
            Err(id) => {
                // forward wake up to the task that own the connection
                cx.scheduler().schedule(id);
                return;
            }
        };
        match self.shared.local().pop_task() {
            Some(task) => {
                drop(handle);
                // wake task that enquing for connection
                cx.scheduler().schedule(task);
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
