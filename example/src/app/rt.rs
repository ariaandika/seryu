use core::marker::PhantomPinned;
use core::ops;

use genos::arch;
use seryu::event::Epoll;
use seryu::os::Socket;

use crate::app::{EventKind, TaskId};
use crate::http::Hooks;
use crate::shared::Error;

// ===== Rt =====

pub struct Rt {
    pub poll: Epoll,
    _p: PhantomPinned,
}

impl Rt {
    pub fn new() -> Result<Self, Error> {
        Ok(Self { poll: Epoll::new()?, _p: PhantomPinned })
    }

    pub fn setup(&self) {
        unsafe { arch::wrgsbase(self as *const _ as u64) };
    }
}

// ===== GlobalRt =====

pub struct GlobalRt;

impl ops::Deref for GlobalRt {
    type Target = Rt;

    fn deref(&self) -> &Self::Target {
        unsafe { &mut *(arch::rdgsbase() as *mut _) }
    }
}

impl Hooks for GlobalRt {
    fn added(&mut self, id: TaskId, socket: &Socket) {
        self.poll
            .add(socket, EventKind::Client(id))
            .expect("failed to add client fd");
    }

    fn removed(&mut self, _: TaskId, socket: &Socket) {
        let _ = self.poll.delete(socket);
    }
}
