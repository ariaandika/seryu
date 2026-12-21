use core::pin;
use core::task::{self, Poll};

use crate::db::{ConnHandle, SharedDb};
use crate::task::Context;

/// A future for queueing a db connection.
#[must_use = "futures do nothing unless you `.await` or poll them"]
pub struct Acquire {
    is_queued: bool,
    shared: SharedDb,
}

impl Acquire {
    /// Creates new [`Acquire`].
    pub(super) fn new(shared: SharedDb) -> Self {
        Self { is_queued: false, shared }
    }
}

impl Drop for Acquire {
    fn drop(&mut self) {
        if self.is_queued {
            todo!("enqued `Acquire` cancellation")
        }
    }
}

impl Future for Acquire {
    type Output = ConnHandle;

    fn poll(self: pin::Pin<&mut Self>, cx: &mut task::Context<'_>) -> Poll<Self::Output> {
        let me = self.get_mut();
        let cx2 = Context::from_cx(cx);
        let task = cx2.task_id();

        match me.shared.acquire(cx2.scheduler()) {
            Some(conn) => {
                me.is_queued = false;
                let conn = ConnHandle::new(conn, me.shared.clone(), cx2.scheduler().clone());
                Poll::Ready(conn)
            }
            None => {
                if !me.is_queued {
                    me.shared.queue().schedule(task);
                    me.is_queued = true;
                }
                Poll::Pending
            }
        }
    }
}
