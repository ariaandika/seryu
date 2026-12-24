use core::alloc::Allocator;
use core::cell::Cell;
use core::marker;
use core::mem::MaybeUninit;

use core_alloc::boxed::Box;

/// Shareable stack data structure.
pub struct StackCell<T, A: Allocator> {
    stack: Stack<T>,
    buf: Box<[Entry<T>], A>,
}

impl<T, A: Allocator> Drop for StackCell<T, A> {
    fn drop(&mut self) {
        // SAFETY: called in drop implementation
        unsafe { self.stack.drop_in_place(Box::as_mut_ptr(&mut self.buf)) };
    }
}

impl<T, A: Allocator> StackCell<T, A> {
    pub fn new(cap: usize, alloc: A) -> Self {
        let buf = Box::new_uninit_slice_in(cap, alloc);
        // SAFETY: `Cell<T>` is transparet over `T`, and `T` is `MaybeUninit`
        let buf = unsafe { buf.assume_init() };
        Self { stack: Stack::new(), buf }
    }

    pub fn push(&self, value: T) -> Result<(), T> {
        self.stack.push(&self.buf, value)
    }

    pub fn pop(&self) -> Option<T> {
        self.stack.pop(&self.buf)
    }
}

// ===== Stack =====

type Entry<T> = Cell<MaybeUninit<T>>;

type Buffer<T> = [Entry<T>];

struct Stack<T> {
    len: Cell<usize>,
    phantom: marker::PhantomData<fn() -> T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Self { len: Cell::new(0), phantom: marker::PhantomData }
    }

    /// # Safety
    ///
    /// See [`core::ptr::drop_in_place`].
    unsafe fn drop_in_place(&mut self, buf: *mut Buffer<T>) {
        // SAFETY:
        // * `len <= buf.len()`
        // * caller guarantee `drop_in_place` safety
        unsafe {
            buf.cast::<Entry<T>>()
                .cast_slice(self.len.get())
                .drop_in_place()
        };
    }

    fn push(&self, buf: &Buffer<T>, value: T) -> Result<(), T> {
        let len = self.len.get();
        if len == buf.len() {
            return Err(value);
        }

        // SAFETY: `len <= buf.len()`
        let entry = unsafe { buf.get_unchecked(len) };
        entry.set(MaybeUninit::new(value));

        self.len.set(len + 1);
        Ok(())
    }

    fn pop(&self, buf: &Buffer<T>) -> Option<T> {
        let len = self.len.get();
        let new_len = len.checked_sub(1)?;

        // SAFETY: `len <= buf.len()`
        let entry = unsafe { buf.get_unchecked(new_len) };
        let value = entry.replace(MaybeUninit::uninit());
        // SAFETY: `new_len` points to the last initialized element
        let value = unsafe { value.assume_init() };

        self.len.set(new_len);
        Some(value)
    }
}
