use core::cell::{Cell, UnsafeCell};
use core::mem::ManuallyDrop;
use core::ptr::NonNull;
use core::{fmt, marker, ops};

/// A lock based shareable mutable container.
///
/// This struct wraps a value, preventing direct access. An exclusive reference to the inner value
/// can be obtained by calling [`LockCell::acquire`]. This will prevent other attempt at acquiring
/// access, until the returned reference guard is dropped.
///
/// # Holding lock across scopes
///
/// The reference guard can be leaked using [`LockGuard::leak`], preventing the guard to
/// automatically unlock the lock. This allows caller to opt out of the RAII guard, and holds
/// exclusive reference across scopes.
///
/// The initial use case of this is, with completion model I/O, the kernel needs to own the buffer
/// until completion while preventing application access. With this, application can use strict and
/// safe methods, while I/O calls can use the flexible but unsafe methods.
///
/// # Comparison with [`RefCell`].
///
/// This can be thought of [`RefCell`] that can only borrow exclusive reference.
///
/// Although `RefCell` reference guard can be leaked, to "unleak" it requires mutable reference to
/// the `RefCell`. It defer the unleaking safety requirement outside the `RefCell` itself.
///
/// This struct enforce unleaking safety requirement right away, because thats part of this struct
/// responsibility. Therefore, only shared reference will ever be needed.
///
/// [`RefCell`]: core::cell::RefCell
pub struct LockCell<T: ?Sized> {
    lock: Cell<bool>,
    value: UnsafeCell<T>,
}

impl<T: ?Sized> LockCell<T> {
    /// Creates new [`LockCell`] with given value.
    #[inline]
    pub const fn new(value: T) -> Self
    where
        T: Sized,
    {
        Self { lock: Cell::new(false), value: UnsafeCell::new(value) }
    }

    /// Returns `true` if the lock is locked.
    #[inline]
    pub const fn is_locked(&self) -> bool {
        self.lock.get()
    }

    /// Returns the [`UnsafeCell`] of the underlying value.
    ///
    /// This can be used by lock holder to re-obtain the exclusive reference. As long as the lock
    /// still locked, there is no safe way to obtain an exclusive reference.
    #[inline]
    pub const fn as_unsafe_cell(&self) -> &UnsafeCell<T> {
        &self.value
    }

    /// Returns exclusive reference to the underlying value.
    ///
    /// This is safe because it requires exclusive reference of the lock.
    #[inline]
    pub const fn get_mut(&mut self) -> &mut T {
        self.value.get_mut()
    }
}

#[expect(unsafe_code, reason = "`Lock` is a wrapper for `UnsafeCell`")]
impl<T: ?Sized> LockCell<T> {
    /// Try to acquire an exclusive reference of the underlying value.
    ///
    /// Returns [`None`] if the lock is locked.
    ///
    /// The returned guard can be dereferenced to get the exclusive reference. The guard will
    /// automatically unlock the lock on drop.
    #[inline]
    pub fn acquire(&self) -> Option<LockGuard<'_, T>> {
        if self.lock.replace(true) {
            return None;
        }
        // SAFETY: `UnsafeCell` is non-null
        let value = unsafe { NonNull::new_unchecked(self.value.get()) };
        Some(LockGuard { lock: &self.lock, value, phantom: marker::PhantomData })
    }

    /// Unlock the lock.
    ///
    /// This is used with [`LockGuard::leak`] to hold lock across scopes.
    ///
    /// # Safety
    ///
    /// There must not be any alive reference to the underlying value.
    #[inline]
    pub unsafe fn unlock(&self) {
        self.lock.set(false);
    }
}

impl<T: ?Sized + fmt::Debug> fmt::Debug for LockCell<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lock")
            .field("lock", &self.lock)
            .field_with("value", |f| match self.acquire() {
                Some(value) => value.fmt(f),
                None => f.write_str("<locked>"),
            })
            .finish()
    }
}

// ===== LockGuard =====

pub struct LockGuard<'a, T: ?Sized + 'a> {
    lock: &'a Cell<bool>,
    value: NonNull<T>,
    phantom: marker::PhantomData<&'a mut T>,
}

impl<'a, T: ?Sized + 'a> Drop for LockGuard<'a, T> {
    #[inline]
    fn drop(&mut self) {
        self.lock.set(false);
    }
}

impl<'a, T: ?Sized + 'a> LockGuard<'a, T> {
    /// Let the guard down.
    ///
    /// As a consequence, the original lock will remain locked.
    #[inline]
    pub fn leak(guard: Self) -> &'a mut T {
        // SAFETY: with the acquired lock remain locked, the exclusive reference always valid
        unsafe { ManuallyDrop::new(guard).value.as_mut() }
    }

    fn get(&self) -> &T {
        // SAFETY: `self.lock` guarantee exclusive reference
        unsafe { self.value.as_ref() }
    }

    fn get_mut(&mut self) -> &mut T {
        // SAFETY: `self.lock` guarantee exclusive reference
        unsafe { self.value.as_mut() }
    }
}

impl<'a, T: ?Sized + 'a> ops::Deref for LockGuard<'a, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.get()
    }
}

impl<'a, T: ?Sized + 'a> ops::DerefMut for LockGuard<'a, T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.get_mut()
    }
}

impl<'a, T: ?Sized + 'a + fmt::Debug> fmt::Debug for LockGuard<'a, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        T::fmt(self, f)
    }
}
