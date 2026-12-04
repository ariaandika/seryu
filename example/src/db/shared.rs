use core::alloc::{Allocator, Layout};
use core::cell::{Cell, UnsafeCell};
use core::ops;
use core::ptr::NonNull;

use core_alloc::alloc;

use crate::alloc::Brk as Alloc;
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

enum ConnState {
    Create,
    Ok,
}

impl Shared {
    pub fn new(db_task: TaskId, user: &'static str, global: Scheduler, conn: Postgres) -> Self {
        let local = Scheduler::new();
        Self {
            db_task,
            user,
            global,
            local,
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

    pub fn acquire(&self, id: TaskId) -> Result<OwnedHandle, TaskId> {
        match self.owner.get() {
            None => {
                self.owner.set(Some(id));
                Ok(OwnedHandle(NonNull::from_ref(self)))
            }
            Some(id) => Err(id),
        }
    }
}

// ===== SharedHandle =====

pub struct SharedHandle(NonNull<Shared>);

impl SharedHandle {
    pub fn new(db_task: TaskId, user: &'static str, scheduler: Scheduler, conn: Postgres) -> Self {
        let layout = Layout::new::<Shared>();
        let Ok(ptr) = Alloc.allocate(layout) else { alloc::handle_alloc_error(layout) };
        unsafe {
            ptr.cast()
                .write(Shared::new(db_task, user, scheduler, conn))
        };
        Self(ptr.cast())
    }
}

impl ops::Deref for SharedHandle {
    type Target = Shared;

    fn deref(&self) -> &Self::Target {
        unsafe { self.0.as_ref() }
    }
}

impl Clone for SharedHandle {
    fn clone(&self) -> Self {
        Self(self.0)
    }
}

// ===== OwnedHandle =====

pub struct OwnedHandle(NonNull<Shared>);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        self.owner.set(None);
    }
}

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
        unsafe { self.0.as_ref() }
    }
}
