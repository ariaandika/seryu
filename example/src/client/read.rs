use core::mem::MaybeUninit;
use core::ptr;
use core::task::Poll;

use seryu::os::{ReadError, Socket};

// ===== ReadBuf =====

pub struct ReadBuf {
    off: usize,
    len: usize,
}

impl ReadBuf {
    pub fn new() -> Self {
        Self { off: 0, len: 0 }
    }

    pub fn advance(&mut self, count: usize) {
        self.off += count;
    }

    pub fn as_mut_bytes<'a>(&self, buf: &'a mut [MaybeUninit<u8>]) -> &'a mut [u8] {
        unsafe { buf.get_unchecked_mut(self.off..self.len).assume_init_mut() }
    }

    pub fn backshift(&mut self, buf: &mut [MaybeUninit<u8>]) {
        if self.off == self.len {
            self.off = 0;
            self.len = 0;
        } else {
            let rem = self.len - self.off;
            if rem < self.len / 2 {
                let ptr = buf.as_mut_ptr();
                unsafe { ptr::copy_nonoverlapping(ptr.add(self.off), ptr, rem) };
            }
        }
    }

    /// Returns `is_eof`.
    pub fn poll_read(
        &mut self,
        io: &Socket,
        buf: &mut [MaybeUninit<u8>],
    ) -> Poll<Result<bool, ReadError>> {
        let buf = unsafe { buf.get_unchecked_mut(self.len..) };
        io.poll_read(buf).map_ok(|read| {
            self.len += read;
            read == 0
        })
    }
}
