use core::mem::MaybeUninit;
use core::ptr::NonNull;

use crate::alloc;

pub struct Buffer {
    ptr: NonNull<u8>,
    len: usize,
    cap: usize,
}

#[expect(unsafe_code, reason = "`Buffer` raw bytes wrapper")]
impl Buffer {
    pub fn as_slice(&mut self) -> &[u8] {
        // SAFETY: `self.len` represent initialized bytes
        unsafe { self.ptr.cast_slice(self.len).as_ref() }
    }

    pub fn spare_mut(&mut self) -> &mut [MaybeUninit<u8>] {
        // SAFETY: `self.len <= self.cap`
        unsafe {
            self.ptr
                .cast()
                .add(self.len)
                .cast_slice(self.cap - self.len)
                .as_mut()
        }
    }
}

impl Buffer {
    pub const fn empty() -> Self {
        Self { ptr: NonNull::dangling(), len: 0, cap: 0 }
    }

    pub fn alloc_static(cap: usize) -> Buffer {
        let layout = alloc::layout_array::<u8>(cap);
        let ptr = alloc::alloc_raw(layout, &alloc::StaticAlloc);
        Self { ptr: ptr.cast(), len: 0, cap }
    }

    pub fn write(&mut self, bytes: &[u8]) -> usize {
        let spare = self.spare_mut();
        let len = spare.len().min(bytes.len());
        spare[..len].write_copy_of_slice(&bytes[..len]);
        self.len += len;
        len
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }
}
