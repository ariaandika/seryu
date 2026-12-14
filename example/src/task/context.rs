use core::{mem, ptr, task};

use crate::task::{Scheduler, TaskId};

// ===== ContextData =====

struct ContextData<'a> {
    id: TaskId,
    scheduler: &'a Scheduler,
}

// ===== Context =====

pub struct Context<'a> {
    data: ContextData<'a>,
}

impl<'a> Context<'a> {
    pub fn new(id: TaskId, scheduler: &'a Scheduler) -> Self {
        Self { data: ContextData { id, scheduler } }
    }

    pub fn scheduler(&self) -> &'a Scheduler {
        self.data.scheduler
    }

    pub fn std_context(&'a self) -> StdContext<'a> {
        StdContext::new(self)
    }

    pub fn from_cx(cx: &mut task::Context<'a>) -> &'a StdContext<'a> {
        StdContext::from_cx(cx)
    }
}

// ===== Waker =====

/// Subset of [`Context`], for [`Future`] compatibility.
pub struct StdContext<'a> {
    data: &'a ContextData<'a>,
    waker: Option<mem::ManuallyDrop<task::Waker>>,
}

static VTABLE: task::RawWakerVTable = {
    fn no<T, U>(_: T) -> U {
        unreachable!("any `core::task` methods should not be used")
    }
    task::RawWakerVTable::new(no, no, no, no)
};

impl<'a> StdContext<'a> {
    fn new(cx: &'a Context<'a>) -> Self {
        Self { data: &cx.data, waker: None }
    }

    fn from_cx(cx: &task::Context<'a>) -> &'a mut Self {
        // very defensive assert, user must create context from `Context::std_context`
        assert!(ptr::eq(cx.waker().vtable(), &VTABLE));

        // SAFETY: `waker().data()` is stable address of `*mut Self`
        unsafe { &mut *(cx.waker().data() as *mut Self) }
    }

    pub fn context(&mut self) -> task::Context<'_> {
        let addr = self as *mut Self as _;
        // SAFETY:
        // * `addr` is stable address, because borrowed by returned `Context`
        // * single threaded, targetting the unstable `LocalWaker`
        let waker = unsafe { task::Waker::new(addr, &VTABLE) };
        let waker = self.waker.insert(mem::ManuallyDrop::new(waker));
        task::Context::from_waker(waker)
    }

    pub fn task_id(&self) -> TaskId {
        self.data.id
    }

    pub fn scheduler(&self) -> &'a Scheduler {
        self.data.scheduler
    }
}
