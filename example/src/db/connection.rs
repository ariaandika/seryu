use core::ops;

use crate::db::shared::OwnedHandle;
use crate::pg::Postgres;

pub struct Connection {
    conn: OwnedHandle,
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.conn.global().schedule(self.conn.db_task());
    }
}

impl Connection {
    pub(super) fn new(conn: OwnedHandle) -> Self {
        Self { conn }
    }

    pub(super) fn need_startup(&self) -> bool {
        self.conn.need_startup()
    }

    pub(super) fn set_startup(&mut self) {
        self.conn.set_startup()
    }
}

impl ops::Deref for Connection {
    type Target = Postgres;

    fn deref(&self) -> &Self::Target {
        self.conn.get()
    }
}

impl ops::DerefMut for Connection {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.conn.get_mut()
    }
}
