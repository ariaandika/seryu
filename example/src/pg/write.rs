use core::mem::MaybeUninit;
use core::task::{Context, Poll};

use core_alloc::boxed::Box;
use seryu::alloc::{MmapAlloc, OutOfCapacity};
use seryu::bytes::BufMut;
use seryu::os::{Socket, WriteError};
use seryu::postgres::Encode;

// ===== WriteBuf =====

pub struct WriteBuf {
    buf: Box<[MaybeUninit<u8>; Self::CAPACITY], MmapAlloc>,
    len: usize,
    off: usize,
}

// ===== getters/setters =====

impl WriteBuf {
    pub const CAPACITY: usize = 1024;

    pub fn new() -> Self {
        let buf = Box::map(Box::new_uninit_in(MmapAlloc), |e| e.transpose());
        Self { buf, len: 0, off: 0 }
    }

    pub fn clear(&mut self) {
        self.len = 0;
        self.off = 0;
    }
}

// ===== impl BufMut =====

impl BufMut for &mut WriteBuf {
    fn spare_mut(&mut self) -> &mut [MaybeUninit<u8>] {
        unsafe { self.buf.get_unchecked_mut(self.len..) }
    }

    unsafe fn advance_mut(&mut self, count: usize) {
        self.len += count;
    }
}

// ===== OS =====

impl WriteBuf {
    /// Flush buffer.
    pub fn poll_flush(
        &mut self,
        io: &Socket,
        _cx: &mut Context<'_>,
    ) -> Poll<Result<(), WriteError>> {
        match self.flush_sync(io) {
            Ok(ok) => Poll::Ready(Ok(ok)),
            Err(err) => {
                if err.code().is_retry() {
                    // cx.register_task_write();
                    Poll::Pending
                } else {
                    Poll::Ready(Err(err))
                }
            }
        }
    }

    pub fn flush_sync(&mut self, io: &Socket) -> Result<(), WriteError> {
        let buf = unsafe { self.buf.get_unchecked_mut(..self.len).assume_init_ref() };
        while let Some(bytes) = buf.get(self.off..)
            && !bytes.is_empty()
        {
            let Poll::Ready(write) = io.poll_write(buf)? else {
                unreachable!("socket is nonblocking");
            };
            self.off += write;
        }
        self.clear();
        Ok(())
    }
}

// ===== protocol =====

impl WriteBuf {
    pub fn write_msg<M: Encode>(&mut self, msg: M) -> Result<(), OutOfCapacity> {
        msg.encode_msg(self)
    }
}
