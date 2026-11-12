use core::mem::MaybeUninit;
use core::task::{Poll, ready};

use genos::sys;
use seryu::bytes::BufMut;
use seryu::h1;
use seryu::os::{Socket, WriteError};

use crate::shared::Error;

// ===== Writer =====

pub struct Writer {
    off: usize,
    len: usize,
}

impl Writer {
    pub fn new() -> Self {
        Self { off: 0, len: 0 }
    }

    pub fn clear(&mut self) {
        self.off = 0;
        self.len = 0;
    }

    pub fn write_buf<'a>(&'a mut self, buf: &'a mut [MaybeUninit<u8>]) -> WriteBuf<'a> {
        WriteBuf { writer: self, buf }
    }

    pub fn poll_flush(
        &mut self,
        io: &Socket,
        buf: &[MaybeUninit<u8>],
    ) -> Poll<Result<(), WriteError>> {
        let bytes = unsafe { buf.get_unchecked(..self.len).assume_init_ref() };
        while let Some(bytes) = bytes.get(self.off..)
            && !bytes.is_empty()
        {
            let write = ready!(io.poll_write(bytes))?;
            if write == 0 {
                return Poll::Ready(Err(WriteError::from(sys::ErrCode::ECONNABORTED)));
            }
            self.off += write
        }
        self.clear();
        Poll::Ready(Ok(()))
    }
}

pub struct WriteBuf<'a> {
    writer: &'a mut Writer,
    buf: &'a mut [MaybeUninit<u8>],
}

impl BufMut for WriteBuf<'_> {
    #[inline]
    fn spare_mut(&mut self) -> &mut [MaybeUninit<u8>] {
        unsafe { self.buf.get_unchecked_mut(self.writer.len..) }
    }

    #[inline]
    unsafe fn advance_mut(&mut self, count: usize) {
        self.writer.len += count;
    }
}

pub fn response_writer<B: BufMut>(mut write_buf: B) -> Result<(), Error> {
    h1::StatusLine { version: b"HTTP/1.1", status: b"200", reason: b"OK" }
        .serialize(&mut write_buf)?;
    h1::Field::new(b"Content-Length", b"0").serialize(&mut write_buf)?;
    h1::Field::serialize_eoh(&mut write_buf)?;
    Ok(())
}
