use core::alloc::{Allocator, Layout};
use core::cell::{Cell, UnsafeCell};
use core::ptr::NonNull;
use core::{marker, ops};

use core_alloc::alloc;

use crate::alloc::Brk;

// ===== Ring =====

const CAP: usize = 32;

pub(super) struct Ring<T> {
    ref_count: Cell<usize>,
    head: Cell<usize>,
    tail: Cell<usize>,
    // buf: [UnsafeCell<T>; CAP],
    _p: marker::PhantomData<Cell<T>>,
}

impl<T> Ring<T> {
    fn layout() -> Layout {
        Layout::new::<Self>()
            .extend(Layout::new::<[T; CAP]>())
            .unwrap()
            .0
    }

    fn new() -> Self {
        Self {
            head: Cell::new(0),
            tail: Cell::new(0),
            ref_count: Cell::new(1),
            _p: marker::PhantomData,
        }
    }

    fn ref_inc(&self) {
        self.ref_count.update(|rc| rc + 1);
    }

    fn ref_dec(&self) {
        self.ref_count.update(|rc| rc - 1);
    }

    fn entry(&self, idx: usize) -> &UnsafeCell<T> {
        unsafe {
            &*(self as *const Self)
                .add(1)
                .cast::<UnsafeCell<T>>()
                .add(idx)
        }
    }

    pub fn push(&self, value: T) -> Result<(), T> {
        let Self { head, tail, .. } = self;

        let headv = head.get();
        let tailv = tail.get();
        let next = (tailv + 1) & (CAP - 1);

        if next == headv {
            return Err(value);
        }

        unsafe { self.entry(tailv).get().write(value) };
        tail.set(next);
        Ok(())
    }

    pub fn pop(&self) -> Option<T> {
        let Self { head, tail, .. } = self;

        let headv = head.get();
        let tailv = tail.get();

        if headv == tailv {
            return None;
        }

        let value = unsafe { self.entry(tailv).get().read() };
        head.set((headv + 1) & (CAP - 1));
        Some(value)
    }
}

// ===== Handle =====

pub(super) struct Handle<T> {
    ptr: NonNull<Ring<T>>,
    _p: marker::PhantomData<Ring<T>>,
}

impl<T> Drop for Handle<T> {
    fn drop(&mut self) {
        self.ref_dec();
        if self.ref_count.get() == 0 {
            unsafe { Brk.deallocate(self.ptr.cast(), Ring::<T>::layout()) };
        }
    }
}

impl<T> Handle<T> {
    pub fn new() -> Self {
        let Ok(ptr) = Brk.allocate(Ring::<T>::layout()) else {
            alloc::handle_alloc_error(Ring::<T>::layout())
        };
        unsafe { ptr.cast().write(Ring::<T>::new()) };
        Self { ptr: ptr.cast(), _p: marker::PhantomData }
    }
}

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        self.ref_inc();
        Self { ptr: self.ptr, _p: marker::PhantomData }
    }
}

impl<T> ops::Deref for Handle<T> {
    type Target = Ring<T>;

    fn deref(&self) -> &Self::Target {
        unsafe { self.ptr.as_ref() }
    }
}
