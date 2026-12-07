use core::cell::{Cell, UnsafeCell};
use core::ops;

use crate::alloc::StaticRef;
use crate::pg::Postgres;
use crate::task::{Scheduler, TaskId};

pub struct Shared {
    db_task: TaskId,
    user: &'static str,
    global: Scheduler,
    local: Scheduler,

    // `conn` exclusive owner
    owner: Cell<Option<TaskId>>,
    // statically owned by `OwnedHandle`
    conn: UnsafeCell<Postgres>,
    state: UnsafeCell<ConnState>,
}

pub type SharedHandle = StaticRef<Shared>;

enum ConnState {
    Create,
    Ok,
}

impl Shared {
    pub fn new(db_task: TaskId, user: &'static str, global: Scheduler, conn: Postgres) -> Self {
        Self {
            db_task,
            user,
            global,
            local: Scheduler::new(),
            owner: Cell::new(None),
            conn: UnsafeCell::new(conn),
            state: UnsafeCell::new(ConnState::Create),
        }
    }

    pub fn global(&self) -> &Scheduler {
        &self.global
    }

    pub fn local(&self) -> &Scheduler {
        &self.local
    }

    pub fn user(&self) -> &str {
        self.user
    }

    pub fn db_task(&self) -> TaskId {
        self.db_task
    }

    pub fn acquire(handle: &SharedHandle, id: TaskId) -> Result<OwnedHandle, TaskId> {
        match handle.owner.get() {
            None => {
                handle.owner.set(Some(id));
                Ok(OwnedHandle(*handle))
            }
            Some(id) => Err(id),
        }
    }
}

// ===== OwnedHandle =====

pub struct OwnedHandle(SharedHandle);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        self.owner.set(None);
    }
}

#[expect(unsafe_code, reason = "`OwnedHandle` exclusive reference wrapper")]
impl OwnedHandle {
    pub fn get(&self) -> &Postgres {
        debug_assert!(self.owner.get().is_some());
        // SAFETY: `OwnedHandle` statically claim ownership of `shared.conn`
        unsafe { self.conn.as_ref_unchecked() }
    }

    pub fn get_mut(&mut self) -> &mut Postgres {
        debug_assert!(self.owner.get().is_some());
        // SAFETY: `OwnedHandle` statically claim ownership of `shared.conn`
        unsafe { self.conn.as_mut_unchecked() }
    }

    pub fn need_startup(&self) -> bool {
        // SAFETY: `OwnedHandle` statically claim ownership of `shared.state`
        matches!(unsafe { self.state.get().read() }, ConnState::Create)
    }

    pub fn set_startup(&mut self) {
        // SAFETY: `OwnedHandle` statically claim ownership of `shared.state`
        unsafe { self.state.get().write(ConnState::Ok) };
    }
}

impl ops::Deref for OwnedHandle {
    type Target = Shared;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
