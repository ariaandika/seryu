use core::pin::Pin;
use core::task::{self, Poll, ready};

use seryu::postgres::frontend;

use crate::db::Connection;
use crate::db::shared::{Shared, SharedHandle};
use crate::pg::startup::Startup;
use crate::shared::Result;
use crate::task::Context;

pub struct Acquire {
    phase: Phase,
    shared: SharedHandle,
}

enum Phase {
    Acquire { queue: bool },
    Startup(Startup, Option<Connection>),
}

impl Drop for Acquire {
    fn drop(&mut self) {
        if matches!(self.phase, Phase::Acquire { queue: true }) {
            todo!("enqued acquire cancellation")
        }
    }
}

impl Acquire {
    pub(super) fn new(shared: SharedHandle) -> Self {
        Self { phase: Phase::Acquire { queue: false }, shared }
    }
}

impl Future for Acquire {
    type Output = Result<Connection>;

    fn poll(self: Pin<&mut Self>, cx: &mut task::Context<'_>) -> Poll<Self::Output> {
        let me = self.get_mut();
        let cx2 = Context::from_cx(cx);
        let id = cx2.task_id();

        loop {
            match &mut me.phase {
                Phase::Acquire { queue } => match Shared::acquire(&me.shared, id) {
                    Ok(handle) => {
                        let mut conn = Connection::new(handle, cx2.scheduler().clone());
                        if conn.need_startup() {
                            conn.write_startup(&frontend::Startup {
                                user: me.shared.user(),
                                database: None,
                                replication: None,
                            })?;
                            me.phase = Phase::Startup(Startup::new(), Some(conn));
                            continue;
                        }
                        me.phase = Phase::Acquire { queue: false };
                        return Poll::Ready(Ok(conn));
                    }
                    Err(_) => {
                        if !*queue {
                            me.shared.local().schedule(id);
                            *queue = true;
                        }
                        return Poll::Pending;
                    }
                },
                Phase::Startup(phase, conn_opt) => {
                    let conn = conn_opt.as_mut().expect("poll after ready");
                    ready!(conn.poll_flush(cx))?;

                    let res = loop {
                        let msg = ready!(conn.poll_msg(cx))?;
                        if let Poll::Ready(res) = phase.poll_msg(msg) {
                            break res;
                        }
                    };

                    let mut conn = conn_opt.take().expect("poll after ready");
                    return Poll::Ready(match res {
                        Ok(()) => {
                            conn.set_startup();
                            Ok(conn)
                        }
                        Err(err) => Err(err.into()),
                    });
                }
            }
        }
    }
}
