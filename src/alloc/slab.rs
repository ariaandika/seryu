//! [`Slab`] associated types.
use core::alloc::{Allocator, Layout};
use core::mem::MaybeUninit;
use core::{hint, mem, ptr};

use core_alloc::alloc::{Global, handle_alloc_error};
use core_alloc::boxed::Box;

// ===== Slab =====

pub struct Slab<T, A: Allocator = Global> {
    entries: Box<[MaybeUninit<Entry<T>>], A>,
    len: usize,
    next_key: usize,
}

enum Entry<T> {
    Some(T),
    None(usize),
}

// `Box::new_uninit_slice_in` gatekeeped by `#![feature(allocator_ext)]`
fn box_slice<T, A: Allocator>(cap: usize, alloc: A) -> Box<[MaybeUninit<T>], A> {
    let layout = Layout::array::<T>(cap).expect("capacity overflow");
    let Ok(ok) = alloc.allocate(layout) else { handle_alloc_error(layout) };
    debug_assert_eq!(ok.len(), cap * size_of::<T>());
    // SAFETY: eat shit
    unsafe { Box::from_non_null_in(ptr::NonNull::slice_from_raw_parts(ok.cast(), cap), alloc) }
}

impl<T, A: Allocator> Slab<T, A> {
    #[inline]
    pub fn new(cap: usize, alloc: A) -> Self {
        Self { entries: box_slice(cap, alloc), len: 0, next_key: 0 }
    }

    #[inline]
    pub const fn peek_key(&self) -> usize {
        self.next_key
    }

    #[inline]
    pub fn has_remaining(&mut self) -> bool {
        self.entries.get_mut(self.next_key).is_some()
    }

    #[inline]
    pub fn insert(&mut self, value: T) -> Result<usize, T> {
        let Some(entry) = self.entries.get_mut(self.next_key) else {
            return Err(value);
        };

        let new_entry = Entry::Some(value);
        let key = self.next_key;

        if self.next_key == self.len {
            // appending, entry is not yet initialized
            entry.write(new_entry);
            self.len += 1;
            self.next_key = self.len;
        } else {
            // SAFETY: recycling slot, entry is initialized
            let entry = unsafe { entry.assume_init_mut() };

            let Entry::None(next_key) = mem::replace(entry, new_entry) else {
                unreachable!("slab internal error");
            };
            self.next_key = next_key;
        };

        Ok(key)
    }

    #[inline]
    pub fn get(&self, key: usize) -> Option<&T> {
        debug_assert!(self.len <= self.entries.len());
        if key >= self.len {
            return None;
        }
        let entry = unsafe { self.entries.get_unchecked(key).assume_init_ref() };
        match entry {
            Entry::Some(ok) => Some(ok),
            Entry::None(_) => None,
        }
    }

    fn entry_mut(&mut self, key: usize) -> Option<&mut Entry<T>> {
        debug_assert!(self.len <= self.entries.len());
        if key >= self.len {
            return None;
        }
        Some(unsafe { self.entries.get_unchecked_mut(key).assume_init_mut() })
    }

    #[inline]
    pub fn get_mut(&mut self, key: usize) -> Option<&mut T> {
        self.entry_mut(key).and_then(|e| match e {
            Entry::Some(ok) => Some(ok),
            Entry::None(_) => None,
        })
    }

    #[inline]
    pub fn remove(&mut self, key: usize) -> Option<T> {
        let free_entry = Entry::None(self.next_key);
        let entry = self.entry_mut(key)?;
        let Entry::Some(_) = entry else {
            // dangling key
            return None;
        };
        let Entry::Some(ok) = mem::replace(entry, free_entry) else {
            unsafe { hint::unreachable_unchecked() }
        };
        self.next_key = key;
        Some(ok)
    }

    #[inline]
    pub fn remove_in_place(&mut self, key: usize) -> Option<()> {
        let free_entry = Entry::None(self.next_key);
        let entry = self.entry_mut(key)?;
        let Entry::Some(value) = entry else {
            // dangling key
            return None;
        };
        unsafe {
            ptr::drop_in_place(value);
            ptr::write(entry, free_entry);
        }
        self.next_key = key;
        Some(())
    }
}
