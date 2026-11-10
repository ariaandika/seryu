use core::mem::MaybeUninit;
use core::task::Poll;

use seryu::alloc;
use seryu::os::{ReadError, Socket};

const SIZE: usize = alloc::PAGE_SIZE;
const META: usize = size_of::<usize>() * 2;
const BYTES: usize = SIZE - META;

const _: () = assert!(size_of::<ReadBuf>() == SIZE);

// ===== ReadBuf =====

pub struct ReadBuf {
    off: usize,
    len: usize,
    buf: [MaybeUninit<u8>; BYTES],
}

impl ReadBuf {
    pub fn clear(&mut self) {
        self.off = 0;
        self.len = 0;
    }

    pub fn as_mut_bytes(&mut self) -> &mut [u8] {
        unsafe {
            self.buf
                .get_unchecked_mut(self.off..self.len)
                .assume_init_mut()
        }
    }

    pub fn advance(&mut self, count: usize) {
        self.off += count;
    }

    /// Returns `is_eof`.
    pub fn poll_read(&mut self, io: &Socket) -> Poll<Result<bool, ReadError>> {
        let buf = unsafe { self.buf.get_unchecked_mut(self.len..) };
        io.poll_read(buf).map_ok(|read| {
            self.len += read;
            read == 0
        })
    }
}
