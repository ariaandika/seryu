use core::alloc::{AllocError, Allocator, Layout};
use core::pin::Pin;
use core::ptr::{self, NonNull};
use core::task::{Context, Poll};

// ===== AnyFuture =====

#[repr(C)]
pub struct AnyFuture<A: Allocator> {
    ptr: NonNull<AnyFutureRepr>,
    alloc: A,
}

impl<A: Allocator> AnyFuture<A> {
    pub fn new<F: Future<Output = ()>>(fut: F, alloc: A) -> Result<Self, AllocError> {
        let ptr = alloc.allocate(Layout::new::<AnyFutureRepr<F>>())?;
        unsafe { ptr.cast().write(AnyFutureRepr::new(fut)) };
        Ok(Self { ptr: ptr.cast(), alloc })
    }
}

impl<A: Allocator> Future for AnyFuture<A> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        unsafe { self.map_unchecked_mut(|me| me.ptr.as_mut()) }.poll(cx)
    }
}

impl<A: Allocator> Drop for AnyFuture<A> {
    fn drop(&mut self) {
        unsafe {
            let layout = self.ptr.as_mut().drop_in_place();
            self.alloc.deallocate(self.ptr.cast(), layout);
        }
    }
}

// ===== AnyFutureRepr =====

#[repr(C)]
struct AnyFutureRepr<T = ()> {
    drop: fn(data: *mut ()) -> Layout,
    poll: fn(data: *mut (), cx: &mut Context) -> Poll<()>,
    data: T,
}

impl<T: Future<Output = ()>> AnyFutureRepr<T> {
    fn new(data: T) -> Self {
        Self {
            drop: |p| unsafe {
                ptr::drop_in_place::<T>(p.cast::<T>());
                Layout::new::<AnyFutureRepr<T>>()
            },
            poll: |p, cx| unsafe { Pin::new_unchecked(&mut *p.cast::<T>()).poll(cx) },
            data,
        }
    }
}

impl AnyFutureRepr {
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        unsafe {
            let me = self.get_unchecked_mut();
            let poll = me.poll;
            poll(&raw mut me.data, cx)
        }
    }

    unsafe fn drop_in_place(&mut self) -> Layout {
        let drop = self.drop;
        drop(&raw mut self.data)
    }
}
