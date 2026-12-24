use core::cell::Cell;
use core::mem::MaybeUninit;
use core::ptr::NonNull;
use core::{cmp, marker};

use core_alloc::boxed::Box;

use crate::alloc::{Allocator, LayoutBuilder};

// ===== RingRc =====

/// Reference counted ring buffer.
pub struct RingRc<T, A: Allocator> {
    ptr: NonNull<RingRcRepr<T>>,
    alloc: A,
    phantom: marker::PhantomData<T>,
}

// using DST with `Rc` is practically impossible
struct RingRcRepr<T> {
    ring: Ring<T>,
    ref_count: Cell<usize>,
    cap: usize,
    // buf: [Entry<T>; self.cap],
}

impl<T, A: Allocator> Drop for RingRc<T, A> {
    #[inline]
    fn drop(&mut self) {
        let rc = &self.repr().ref_count;
        rc.update(|e| e - 1);
        if rc.get() == 0 {
            // SAFETY: `ref_count == 0` means there are no reference exists
            unsafe { self.deallocate() };
        }
    }
}

impl<T, A: Allocator + Clone> Clone for RingRc<T, A> {
    #[inline]
    fn clone(&self) -> Self {
        self.repr().ref_count.update(|e| e + 1);
        Self { ptr: self.ptr, alloc: self.alloc.clone(), phantom: marker::PhantomData }
    }
}

impl<T, A: Allocator> RingRc<T, A> {
    fn layout(cap: usize) -> LayoutBuilder {
        let mut layout = LayoutBuilder::new::<Ring<T>>();
        layout.extend_array::<Entry<T>>(cap);
        layout
    }

    pub fn new(cap: usize, alloc: A) -> Self {
        let cap = cap.next_power_of_two();
        let ptr = Self::layout(cap).alloc_raw(&alloc).cast();
        // SAFETY: pointer is returned from allocator
        unsafe { ptr.write(RingRcRepr { ring: Ring::new(), ref_count: Cell::new(1), cap }) };
        Self { ptr, alloc, phantom: marker::PhantomData }
    }

    // This struct is expected to be cloned and have multiple instances, resulting multiple drop call.
    // But most drop call will only decrement the counter, there will only be one deallocation.
    // Therefore only inline the counter decrement.
    #[inline(never)]
    unsafe fn deallocate(&mut self) {
        // SAFETY:
        // * caller guarantee that no reference exists, thus creating exclusive reference is ok
        // * the pointer is not yet deallocated
        let cap = unsafe {
            let repr = self.ptr.as_mut();
            let buf = self.ptr.add(1).cast().cast_slice(repr.cap).as_ptr();
            repr.ring.drop_in_place(buf);
            repr.cap
        };

        let layout = Self::layout(cap).build();
        // SAFETY: caller guarantee that no reference exists
        unsafe { self.alloc.deallocate(self.ptr.cast(), layout) };
    }

    fn repr(&self) -> &RingRcRepr<T> {
        // SAFETY: `self.ptr` always valid as long as there is at least one `Self` exists
        unsafe { self.ptr.as_ref() }
    }

    fn parts(&self) -> (&RingRcRepr<T>, &[Entry<T>]) {
        let me = self.ptr.as_ptr();
        // SAFETY: `self.ptr` always valid as long as there is at least one `Self` exists
        unsafe { (&*me, &*me.add(1).cast::<Entry<T>>().cast_slice((*me).cap)) }
    }

    pub fn push_back(&self, value: T) -> Result<(), T> {
        let (repr, buf) = self.parts();
        repr.ring.push_back(buf, value)
    }

    pub fn pop_front(&self) -> Option<T> {
        let (repr, buf) = self.parts();
        repr.ring.pop_front(buf)
    }
}

// ===== RingCell =====

/// Shareable ring buffer.
pub struct RingCell<T, A: Allocator> {
    ring: Ring<T>,
    buf: Box<[Entry<T>], A>,
}

impl<T, A: Allocator> Drop for RingCell<T, A> {
    fn drop(&mut self) {
        // SAFETY: called in drop implementation
        unsafe { self.ring.drop_in_place(Box::as_mut_ptr(&mut self.buf)) };
    }
}

impl<T, A: Allocator> RingCell<T, A> {
    pub fn new(cap: usize, alloc: A) -> Self {
        let cap = cap.next_power_of_two();
        let buf = Box::new_uninit_slice_in(cap, alloc);
        // SAFETY: `Cell<T>` is transparet over `T`, and `T` is `MaybeUninit`
        let buf = unsafe { buf.assume_init() };
        Self { ring: Ring::new(), buf }
    }

    pub fn is_empty(&self) -> bool {
        self.ring.is_empty()
    }

    pub fn push_back(&self, value: T) -> Result<(), T> {
        self.ring.push_back(&self.buf, value)
    }

    pub fn pop_front(&self) -> Option<T> {
        self.ring.pop_front(&self.buf)
    }
}

// ===== Ring =====

type Entry<T> = Cell<MaybeUninit<T>>;

type Buffer<T> = [Entry<T>];

struct Ring<T> {
    read: Cell<usize>,
    write: Cell<usize>,
    phantom: marker::PhantomData<fn() -> T>,
}

impl<T> Ring<T> {
    fn new() -> Self {
        Self { read: Cell::new(0), write: Cell::new(0), phantom: marker::PhantomData }
    }

    /// # Safety
    ///
    /// See [`core::ptr::drop_in_place`].
    unsafe fn drop_in_place(&mut self, buf: *mut Buffer<T>) {
        let cap = buf.len();
        let buf = buf.cast::<Entry<T>>();
        let readv = self.read.get();
        let writev = self.write.get();

        let (end1, end2) = match readv.cmp(&writev) {
            cmp::Ordering::Less => (writev, 0),
            cmp::Ordering::Equal => (readv, 0),
            cmp::Ordering::Greater => (cap, writev),
        };
        // SAFETY: `read < buf.len()`, `read <= end1`, `end1 <= buf.len()>`
        let s1 = unsafe { buf.add(readv).cast_slice(end1 - readv) };
        let s2 = buf.cast_slice(end2);
        for slice in [s1, s2] {
            // SAFETY: caller guarantee `drop_in_place` safety
            unsafe { slice.drop_in_place() };
        }
    }
}

impl<T> Ring<T> {
    fn is_empty(&self) -> bool {
        self.read.get() == self.write.get()
    }

    fn push_back(&self, buf: &Buffer<T>, value: T) -> Result<(), T> {
        let readv = self.read.get();
        let writev = self.write.get();
        let next = mask(writev + 1, buf.len());

        if next == readv {
            return Err(value);
        }

        // SAFETY:
        // * `write` is always written masked with capacity, thus always in bounds
        // * `write` always points to uninitialized entry
        let entry = unsafe { buf.get_unchecked(writev) };
        entry.set(MaybeUninit::new(value));

        self.write.set(next);
        Ok(())
    }

    fn pop_front(&self, buf: &Buffer<T>) -> Option<T> {
        let readv = self.read.get();
        let writev = self.write.get();

        if readv == writev {
            return None;
        }

        // SAFETY: `read` is always written masked with capacity, thus always in bounds
        let entry = unsafe { buf.get_unchecked(readv) };
        let value = entry.replace(MaybeUninit::uninit());
        // SAFETY: `read != write` and `read` always points to initialized entry
        let value = unsafe { value.assume_init() };

        self.read.set(mask(readv + 1, buf.len()));
        Some(value)
    }
}

fn mask(val: usize, max: usize) -> usize {
    debug_assert!(max.is_power_of_two());
    val & (max - 1)
}
