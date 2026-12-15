use core::mem::MaybeUninit;
use core::task::{Context, Poll, ready};

use core_alloc::boxed::Box;
use seryu::alloc::MmapAlloc;
use seryu::os::{ReadError, Socket};
use seryu::postgres::DecodeError;
use seryu::postgres::backend::Message;

// ===== ReadBuf =====

pub struct ReadBuf {
    buf: Box<[MaybeUninit<u8>; Self::CAPACITY], MmapAlloc>,
    len: usize,
    off: usize,
}

// ===== getters/setters =====

impl ReadBuf {
    pub const CAPACITY: usize = 1024;

    pub fn new() -> Self {
        let buf = Box::map(Box::new_uninit_in(MmapAlloc), |e| e.transpose());
        Self { buf, len: 0, off: 0 }
    }
}

// ===== OS =====

impl ReadBuf {
    /// Returns `is_eof`.
    pub fn poll_read_fd(
        &mut self,
        io: &Socket,
        _cx: &mut Context<'_>,
    ) -> Poll<Result<bool, ReadError>> {
        let buf = unsafe { self.buf.get_unchecked_mut(self.len..) };
        let read = ready!(io.poll_read(buf))?;
        self.len += read;
        Poll::Ready(Ok(read == 0))
    }

    /// Returns `is_eof`.
    pub fn read_fd_sync(&mut self, io: &Socket) -> Result<bool, ReadError> {
        let buf = unsafe { self.buf.get_unchecked_mut(self.len..) };
        let Poll::Ready(read) = io.poll_read(buf)? else {
            unreachable!("socket is nonblocking");
        };
        self.len += read;
        Ok(read == 0)
    }
}

// ===== protocol =====

impl ReadBuf {
    pub fn read_msg(&mut self) -> Result<Option<Message<'_>>, DecodeError> {
        let mut bytes = as_bytes(&*self.buf, self.off, self.len);
        let base = bytes.as_ptr();
        let msg = Message::read(&mut bytes)?;

        let read = unsafe { bytes.as_ptr().offset_from_unsigned(base) };
        advance(&mut self.off, self.len, read);

        Ok(msg)
    }
}

// as standalone function to not borrow the entire `self` lifetime

fn as_bytes(buf: &[MaybeUninit<u8>], off: usize, len: usize) -> &[u8] {
    unsafe { buf.get_unchecked(off..len).assume_init_ref() }
}

fn advance(off: &mut usize, len: usize, count: usize) {
    *off = len.min(*off + count);
}
