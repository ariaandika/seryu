use core::ptr::NonNull;
use core::{fmt, marker, ops};

use crate::alloc::{self, Allocator, Layout};

// ===== Shared =====

/// Shared reference to a value.
///
/// This struct uses manual memory management. Caller is responsible for the memory allocation.
/// Additionally, the inner value will never be dropped automatically.
pub struct Shared<T: ?Sized> {
    ptr: NonNull<T>,
    phantom: marker::PhantomData<T>,
}

#[expect(unsafe_code, reason = "`Shared` is a pointer wrapper")]
impl<T: ?Sized> Shared<T> {
    pub fn new<A: Allocator>(value: T, alloc: &A) -> Self
    where
        T: Sized,
    {
        let ptr = alloc::alloc_in(Layout::new::<T>(), alloc).cast::<T>();
        unsafe { ptr.write(value) };
        Self { ptr, phantom: marker::PhantomData }
    }

    #[inline]
    pub fn from_static(value: &'static T) -> Self {
        Self { ptr: NonNull::from_ref(value), phantom: marker::PhantomData }
    }

    fn get(&self) -> &T {
        // SAFETY: allocation never deallocated, and only shared reference is exposed
        unsafe { self.ptr.as_ref() }
    }
}

impl<T: ?Sized> Clone for Shared<T> {
    #[inline]
    fn clone(&self) -> Self {
        Self { ptr: self.ptr, phantom: marker::PhantomData }
    }
}

impl<T: ?Sized> ops::Deref for Shared<T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.get()
    }
}

impl<T: ?Sized + fmt::Debug> fmt::Debug for Shared<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        T::fmt(self, f)
    }
}
