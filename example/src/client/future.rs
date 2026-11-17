use core::mem::MaybeUninit;
use core::pin::Pin;
use core::task::{Context, Poll, ready};

use genos::fd::{AsFd, BorrowedFd};
use seryu::os::Socket;

use crate::client::{BufferHandle, Handler, ReadBuf, Writer, write};
use crate::http::{Request, RequestData};
use crate::shared::Error;

// ===== Task =====

pub struct ClientFuture<H: Handler> {
    socket: Socket,
    phase: Phase,
    handler: H,
    reader: ReadBuf,
    writer: Writer,

    future: MaybeUninit<H::Future>,
    buffer: BufferHandle,
}

enum Phase {
    ReadRequest,
    Handler,
    WriteResponse,
    Disconnect,
}

impl<H: Handler> ClientFuture<H> {
    pub(super) fn new(socket: Socket, handler: H, buffer: BufferHandle) -> Self {
        Self {
            socket,
            phase: Phase::ReadRequest,
            handler,
            reader: ReadBuf::new(),
            writer: Writer::new(),
            future: MaybeUninit::uninit(),
            buffer,
        }
    }

    pub(super) fn socket(&self) -> &Socket {
        &self.socket
    }
}

impl<H: Handler> AsFd for ClientFuture<H> {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.socket.as_fd()
    }
}

// ===== poll entry point =====

impl<H: Handler> ClientFuture<H> {
    pub(super) fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
        let me = unsafe { self.get_unchecked_mut() };

        loop {
            match &mut me.phase {
                Phase::ReadRequest => {
                    let read_buf = &mut me.buffer.read_buf;
                    let req_buf = &mut me.buffer.req_buf;

                    let mut bytes = &me.reader.as_mut_bytes(read_buf)[..];
                    let base = bytes.as_ptr();

                    let Some(request) = RequestData::read(&mut bytes, req_buf)? else {
                        // no request found, read(2) for request
                        match me.reader.poll_read(&me.socket, read_buf)? {
                            Poll::Ready(is_eof) => {
                                if is_eof {
                                    me.phase = Phase::Disconnect;
                                }
                                continue;
                            }
                            Poll::Pending => {
                                // no data available,
                                // if necessary, reset the read offset
                                me.reader.backshift(read_buf);
                                return Poll::Pending;
                            }
                        }
                    };

                    // request found, mark the bytes as read
                    let read = unsafe { bytes.as_ptr().offset_from_unsigned(base) };
                    me.reader.advance(read);

                    // call the handler
                    let request = unsafe { Request::new(request) };
                    me.future.write(me.handler.handle(request));

                    me.phase = Phase::Handler;
                }
                Phase::Handler => {
                    // poll the handler
                    unsafe {
                        let fut = Pin::new_unchecked(me.future.assume_init_mut());
                        ready!(fut.poll(cx));
                        me.future.assume_init_drop();
                    }

                    // buffer the response
                    let write_buf = me.writer.write_buf(&mut me.buffer.write_buf);
                    write::response_writer(write_buf)?;

                    me.phase = Phase::WriteResponse;
                }
                Phase::WriteResponse => {
                    // write(2) the response
                    if me
                        .writer
                        .poll_flush(&me.socket, &me.buffer.write_buf)?
                        .is_pending()
                    {
                        // TODO: sync "write interest" with "epoll write interest"
                        return Poll::Pending;
                    }

                    // clean up
                    me.phase = Phase::ReadRequest;
                }
                Phase::Disconnect => return Poll::Ready(Ok(())),
            }
        }
    }
}
