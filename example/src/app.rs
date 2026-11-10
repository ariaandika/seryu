use core::alloc::{AllocError, Allocator, Layout};
use core::marker::PhantomPinned;
use core::pin::Pin;
use core::ptr::NonNull;
use core::{mem, ops};

use genos::{arch, mem as brk};
use seryu::event::{Epoll, EventData};
use seryu::os::Socket;

use crate::error::Error;
use crate::http::{Handler, Hooks, Request};
use crate::shared::TaskId;

// ===== EventKind =====

/// Event data.
#[derive(Clone, Copy)]
pub enum EventKind {
    Listener,
    Client(TaskId),
    Signal,
}

impl EventData for EventKind {
    fn from_raw(raw: u64) -> Self {
        unsafe { mem::transmute(raw) }
    }

    fn into_raw(self) -> u64 {
        unsafe { mem::transmute(self) }
    }
}

// ===== Rt =====

pub struct Rt {
    pub poll: Epoll,
    _p: PhantomPinned,
}

impl Rt {
    pub fn new() -> Result<Self, Error> {
        Ok(Self { poll: Epoll::new()?, _p: PhantomPinned })
    }

    pub fn setup(self: Pin<&mut Self>) {
        unsafe {
            let ptr = self.get_unchecked_mut() as *const _;
            arch::wrgsbase(ptr as u64);
        }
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

// ===== AsyncHandler =====

pub struct AsyncHandler<F>(F);

impl<F> AsyncHandler<F> {
    pub fn new(f: F) -> Self {
        Self(f)
    }
}

impl<F: Fn(Request) -> Fut, Fut: Future<Output = ()> + 'static> Handler for AsyncHandler<F> {
    type Future = Fut;

    fn handle(&self, req: Request) -> Self::Future {
        (self.0)(req)
    }
}

// ===== Brk =====

pub struct Brk;

unsafe impl Allocator for Brk {
    #[inline]
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let og = brk::brk(0 as _);
        let pad = og.align_offset(layout.align());

        let total = layout.size() + pad;
        let res = brk::brk(unsafe { og.add(total) }.as_ptr());

        if res == og {
            return Err(AllocError);
        }
        Ok(unsafe { NonNull::slice_from_raw_parts(og.add(pad).cast(), layout.size()) })
    }

    #[inline]
    unsafe fn deallocate(&self, ptr: NonNull<u8>, _: Layout) {
        brk::brk(ptr.as_ptr().cast());
    }
}
