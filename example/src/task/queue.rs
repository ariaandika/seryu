use core::alloc::{Allocator, Layout};
use core::cell::{Cell, UnsafeCell};
use core::ptr::NonNull;
use core::{marker, ops};

use core_alloc::alloc;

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

    pub fn is_empty(&self) -> bool {
        self.head.get() == self.tail.get()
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

        let value = unsafe { self.entry(headv).get().read() };
        head.set((headv + 1) & (CAP - 1));
        Some(value)
    }
}

// ===== Handle =====

pub(super) struct Handle<T, A: Allocator> {
    ptr: NonNull<Ring<T>>,
    alloc: A,
    _p: marker::PhantomData<Ring<T>>,
}

impl<T, A: Allocator> Drop for Handle<T, A> {
    fn drop(&mut self) {
        self.ref_dec();
        if self.ref_count.get() == 0 {
            unsafe { self.alloc.deallocate(self.ptr.cast(), Ring::<T>::layout()) };
        }
    }
}

impl<T, A: Allocator> Handle<T, A> {
    pub fn new(alloc: A) -> Self {
        let layout = Ring::<T>::layout();
        let Ok(ptr) = alloc.allocate(layout) else { alloc::handle_alloc_error(layout) };
        unsafe { ptr.cast().write(Ring::<T>::new()) };
        Self::from_raw(ptr.cast(), alloc)
    }

    fn from_raw(ptr: NonNull<Ring<T>>, alloc: A) -> Self {
        Self { ptr, alloc, _p: marker::PhantomData }
    }
}

impl<T, A: Allocator + Clone> Clone for Handle<T, A> {
    fn clone(&self) -> Self {
        self.ref_inc();
        Self::from_raw(self.ptr, self.alloc.clone())
    }
}

impl<T, A: Allocator> ops::Deref for Handle<T, A> {
    type Target = Ring<T>;

    fn deref(&self) -> &Self::Target {
        unsafe { self.ptr.as_ref() }
    }
}
