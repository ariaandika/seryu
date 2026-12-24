use core::cell::{Cell, RefCell};

use seryu::alloc::Slab;

use crate::alloc::{Locked, Shared, SharedLock, StaticAlloc};
use crate::cell::StackCell;
use crate::db::{ConnId, ConnState, OwnedConn, Session};

const MAX_CONN: usize = 4;

pub struct Pool {
    count: Cell<usize>,
    idle: StackCell<ConnId, StaticAlloc>,
    conns: RefCell<Slab<SharedLock<ConnState>, StaticAlloc>>,
}

impl Pool {
    pub fn new() -> Self {
        Self {
            count: Cell::new(0),
            idle: StackCell::new(MAX_CONN, StaticAlloc),
            conns: RefCell::new(Slab::new(MAX_CONN, StaticAlloc)),
        }
    }

    pub fn can_create_conn(&self) -> bool {
        self.count.get() < MAX_CONN
    }
}

impl Pool {
    // ===== Resource Lifetime =====

    pub fn create(&self, session: Session) -> OwnedConn {
        let mut conns = self.conns.borrow_mut();
        let conn = ConnState::from_startup(ConnId::new(conns.peek_key()), session);
        let conn = SharedLock::new(Shared::new(Locked::<_, ()>::new(conn), &StaticAlloc));
        let owned = conn.try_lock().expect("just been created");
        let res = conns.insert(conn);
        if res.is_err() {
            panic!("max connection exceeded")
        }
        self.count.update(|e| e + 1);
        OwnedConn::new(owned)
    }
}

impl Pool {
    // ===== Resource Acquisition =====

    pub fn acquire(&self) -> Option<OwnedConn> {
        let id = self.idle.pop()?;
        let conn = self
            .conns
            .borrow()
            .get(id.raw())
            .and_then(|e| e.try_lock())
            .expect("corrupted pool idle list");
        Some(OwnedConn::new(conn))
    }

    pub fn release(&self, id: ConnId) {
        if self.idle.push(id).is_err() {
            unreachable!("connection count is exceeding allowed max")
        }
    }
}
