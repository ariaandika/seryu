use core::cell::{Cell, UnsafeCell};
use core::ops;

use crate::alloc::Shared;

// ===== Locked =====

/// Locked value.
///
/// To access the underlying value, caller must attempt to acquire exclusive lock.
pub struct Locked<T, L = ()> {
    lock: Cell<Option<L>>,
    value: UnsafeCell<T>,
}

impl<T, L: Copy> Locked<T, L> {
    pub fn new(value: T) -> Self {
        Self { lock: Cell::new(None), value: UnsafeCell::new(value) }
    }

    pub fn is_locked(&self) -> bool {
        self.lock.get().is_some()
    }

    pub fn try_lock_with(&self, lock: L) -> Result<(), L> {
        match self.lock.get() {
            None => {
                self.lock.set(Some(lock));
                Ok(())
            }
            Some(lock) => Err(lock),
        }
    }
}

impl<T> Locked<T> {
    fn try_lock(&self) -> bool {
        self.try_lock_with(()).is_ok()
    }
}

// ===== SharedLocked =====

/// Locked reference to a value.
///
/// Note that the inner value will never be dropped automatically.
pub struct SharedLock<T, L: Copy = ()> {
    shared: Shared<Locked<T, L>>,
}

impl<T, L: Copy> Drop for SharedLock<T, L> {
    fn drop(&mut self) {
        assert!(!self.shared.is_locked());
    }
}

impl<T> SharedLock<T> {
    pub fn new(shared: Shared<Locked<T>>) -> Self {
        Self { shared }
    }

    pub fn try_lock(&self) -> Option<Lock<T>> {
        self.shared
            .try_lock()
            .then(|| Lock { shared: self.shared.clone() })
    }
}

// impl<T, L: Copy> SharedLock<T, L> {
//     pub fn try_lock_with(&self, lock: L) -> Result<Lock<T, L>, L> {
//         self.shared
//             .try_lock_with(lock)
//             .map(|()| Lock { shared: self.shared.clone() })
//     }
// }

// ===== Lock =====

pub struct Lock<T, L = ()> {
    shared: Shared<Locked<T, L>>,
}

impl<T, L> Drop for Lock<T, L> {
    #[inline]
    fn drop(&mut self) {
        assert!(self.shared.lock.take().is_some());
    }
}

impl<T, L> Lock<T, L> {
    fn get(&self) -> &T {
        // SAFETY: `Lock` statically guarantee exclusive ownership
        unsafe { self.shared.value.as_ref_unchecked() }
    }

    fn get_mut(&mut self) -> &mut T {
        // SAFETY: `Lock` statically guarantee exclusive ownership
        unsafe { self.shared.value.as_mut_unchecked() }
    }
}

impl<T, L> ops::Deref for Lock<T, L> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.get()
    }
}

impl<T, L> ops::DerefMut for Lock<T, L> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.get_mut()
    }
}
