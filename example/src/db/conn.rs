use core::ops;

use crate::alloc::Lock;
use crate::pg::Postgres;

pub type Session = Postgres;

// ===== ConnId =====

#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct ConnId(u32);

impl ConnId {
    pub const fn placeholder() -> ConnId {
        Self(u32::MAX)
    }

    pub const fn new(id: usize) -> Self {
        Self(id as u32)
    }

    pub const fn raw(self) -> usize {
        self.0 as usize
    }
}

impl From<ConnId> for u32 {
    fn from(value: ConnId) -> Self {
        value.0
    }
}

// ===== ConnState =====

pub struct ConnState {
    id: ConnId,
    conn: Session,
}

impl ConnState {
    pub fn from_startup(id: ConnId, session: Session) -> ConnState {
        Self { id, conn: session }
    }
}

// ===== OwnedConn =====

/// Acquired db connection handle.
pub struct OwnedConn(Lock<ConnState>);

impl OwnedConn {
    pub(super) fn new(owned: Lock<ConnState>) -> Self {
        Self(owned)
    }

    pub fn id(&self) -> ConnId {
        self.0.id
    }
}

impl ops::Deref for OwnedConn {
    type Target = Session;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0.conn
    }
}

impl ops::DerefMut for OwnedConn {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0.conn
    }
}
