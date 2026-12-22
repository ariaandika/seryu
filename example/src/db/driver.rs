use core::task::{self, Poll, ready};

use seryu::event::Interest;
use seryu::postgres::frontend;

use crate::alloc::{Shared, StaticAlloc};
use crate::db::{ConnId, DbHandle, DbState, OwnedConn, Session, SharedDb};
use crate::io::IoRegistry;
use crate::log;
use crate::pg::startup::Startup as StartupPhase;
use crate::shared::Result;
use crate::task::{Context, TaskId};

pub struct Database {
    shared: SharedDb,
    startup: Option<Startup>,
}

impl Database {
    pub fn new(user: Shared<str>) -> Self {
        let task = TaskId::new(ConnId::placeholder());
        let state = DbState::new(user, task);
        Self { shared: SharedDb::new(Shared::new(state, &StaticAlloc)), startup: None }
    }

    pub fn handle(&self) -> DbHandle {
        DbHandle::new(self.shared.clone())
    }

    pub fn drive(&mut self, _id: ConnId, cx: &mut Context) {
        if !self.shared.queue().is_empty() {
            self.create_session().expect("todo create session failure");
        }
        self.poll_startup(cx).expect("todo handle startup failure");
    }

    fn create_session(&mut self) -> Result<()> {
        if !self.shared.pool().can_create_conn() {
            // max conn limit
            return Ok(());
        }

        if self.startup.is_some() {
            // already on progress
            return Ok(());
        }

        // create connection on pool
        let conn = Session::connect_default()?;
        let _ = conn.connect().map(|e| e.expect("connect failed"));
        let mut conn = self.shared.pool().create(conn);
        IoRegistry::get().add(&*conn, Interest::READ | Interest::WRITE, TaskId::new(conn.id()))?;

        // initiate a startup
        conn.write_startup(&frontend::Startup {
            user: self.shared.user(),
            database: None,
            replication: None,
        })?;
        self.startup = Some(Startup::new(conn).expect("todo retry failed db socket"));
        Ok(())
    }

    fn poll_startup(&mut self, cx: &mut Context) -> Result<()> {
        let Some(startup) = &mut self.startup else {
            return Ok(());
        };
        let Poll::Ready(()) = startup.poll()? else {
            return Ok(());
        };
        log::info!("[DATABASE] connected");
        self.startup.take();
        if let Some(task) = self.shared.queue().pop_task() {
            cx.scheduler().schedule(task);
        }
        Ok(())
    }
}

// ===== Futures =====

pub struct Startup {
    conn: OwnedConn,
    startup: StartupPhase,
}

impl Startup {
    pub fn new(conn: OwnedConn) -> Result<Self> {
        Ok(Self { conn, startup: StartupPhase::new() })
    }

    pub fn poll(&mut self) -> Poll<Result<()>> {
        let mut cx = task::Context::from_waker(task::Waker::noop());
        ready!(self.conn.poll_flush(&mut cx))?;

        loop {
            let msg = ready!(self.conn.poll_msg(&mut cx))?;
            let Poll::Ready(res) = self.startup.poll_msg(msg) else {
                continue;
            };
            break res?;
        }
        Poll::Ready(Ok(()))
    }
}
