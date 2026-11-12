use core::marker::PhantomPinned;
use core::ops;

use genos::arch;
use seryu::event::Epoll;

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

#[derive(Debug, Clone, Copy)]
pub struct GlobalRt;

impl ops::Deref for GlobalRt {
    type Target = Rt;

    fn deref(&self) -> &Self::Target {
        unsafe { &mut *(arch::rdgsbase() as *mut _) }
    }
}
