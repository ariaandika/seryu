use core::ops;

use crate::db::{Acquire, OwnedConn, Session, SharedDb};
use crate::task::Scheduler;

// ===== DbHandle =====

#[derive(Clone)]
pub struct DbHandle(SharedDb);

impl DbHandle {
    pub(super) fn new(shared: SharedDb) -> Self {
        Self(shared)
    }

    /// Creates a future that queue for a connection.
    ///
    /// If no connection available, this task is queued and will be woken up when there is connection
    /// available.
    pub fn acquire(&self) -> Acquire {
        Acquire::new(self.0.clone())
    }
}

// ===== ConnHandle =====

/// Acquired db connection handle.
pub struct ConnHandle {
    conn: OwnedConn,
    shared: SharedDb,
    scheduler: Scheduler,
}

impl Drop for ConnHandle {
    fn drop(&mut self) {
        self.shared.release(self.conn.id(), &self.scheduler);
    }
}

impl ConnHandle {
    pub(super) fn new(conn: OwnedConn, shared: SharedDb, scheduler: Scheduler) -> Self {
        Self { conn, shared, scheduler }
    }
}

impl ops::Deref for ConnHandle {
    type Target = Session;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.conn
    }
}

impl ops::DerefMut for ConnHandle {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.conn
    }
}
