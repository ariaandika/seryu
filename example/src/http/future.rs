use core::mem::MaybeUninit;
use core::pin::Pin;
use core::task::{Context, Poll, ready};

use seryu::alloc::MmapAlloc;
use seryu::event::Interest;
use seryu::os::Socket;

use crate::http::{Handler, ReadBuf, Request, RequestData, Writer, write};
use crate::shared::Error;

// ===== Task =====

type Mmap<T> = Box<T, MmapAlloc>;

pub struct ClientFuture<H: Handler> {
    state: State,
    handler: H,
    reader: ReadBuf,
    writer: Writer,

    future: MaybeUninit<H::Future>,
    request: Mmap<MaybeUninit<RequestData>>,
    read_buf: Mmap<[MaybeUninit<u8>; 2048]>,
    write_buf: Mmap<[MaybeUninit<u8>; 1024]>,
}

struct State {
    socket: Socket,
    interest: Interest,
    phase: Phase,
}

enum Phase {
    ReadRequest,
    Handler,
    WriteResponse,
    Disconnect,
}

impl<H: Handler> ClientFuture<H> {
    pub(super) fn new(socket: Socket, handler: H) -> Self {
        Self {
            state: State { socket, interest: Interest::READ, phase: Phase::ReadRequest },
            handler,
            reader: ReadBuf::new(),
            writer: Writer::new(),
            future: MaybeUninit::uninit(),
            request: Box::new_in(MaybeUninit::uninit(), MmapAlloc),
            read_buf: Box::new_in([const { MaybeUninit::uninit() }; _], MmapAlloc),
            write_buf: Box::new_in([const { MaybeUninit::uninit() }; _], MmapAlloc),
        }
    }

    pub(super) fn interest(&self) -> Interest {
        self.state.interest
    }

    pub(super) fn set_interest(&mut self, interest: Interest) {
        self.state.interest = interest;
    }

    pub(super) fn socket(&self) -> &Socket {
        &self.state.socket
    }
}

// ===== poll entry point =====

impl<H: Handler> Future for ClientFuture<H> {
    type Output = Result<(), Error>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let me = unsafe { self.get_unchecked_mut() };
        let state = &mut me.state;

        loop {
            match &mut state.phase {
                Phase::ReadRequest => {
                    let bytes = me.reader.as_mut_bytes(me.read_buf.as_mut_slice());

                    // scan for request header
                    let Some(req_bytes) = RequestData::scan(bytes) else {
                        // no request found, read(2) for request
                        match me
                            .reader
                            .poll_read(&state.socket, me.read_buf.as_mut_slice())?
                        {
                            Poll::Ready(is_eof) => {
                                if is_eof {
                                    state.phase = Phase::Disconnect;
                                }
                                continue;
                            }
                            Poll::Pending => {
                                // register read interest
                                state.interest = state.interest | Interest::READ;
                                // if necessary, reset the read offset
                                me.reader.backshift(me.read_buf.as_mut_slice());
                                return Poll::Pending;
                            }
                        }
                    };

                    // request found, mark the bytes as read
                    let read = req_bytes.len();
                    me.reader.advance(read);

                    // parse the request
                    RequestData::parse(req_bytes, &mut me.request)?;
                    let request = Request::new(unsafe { me.request.assume_init_ref() });

                    // call the handler
                    me.future.write(me.handler.handle(request));

                    state.phase = Phase::Handler;
                }
                Phase::Handler => {
                    // poll the handler
                    unsafe {
                        let fut = Pin::new_unchecked(me.future.assume_init_mut());
                        ready!(fut.poll(cx));
                        me.future.assume_init_drop();
                    }

                    // buffer the response
                    let write_buf = me.writer.write_buf(me.write_buf.as_mut_slice());
                    write::response_writer(write_buf)?;

                    state.phase = Phase::WriteResponse;
                }
                Phase::WriteResponse => {
                    // write(2) the response
                    if me
                        .writer
                        .poll_flush(&state.socket, me.write_buf.as_slice())?
                        .is_pending()
                    {
                        // TODO: sync "write interest" with "epoll write interest"
                        state.interest = state.interest | Interest::WRITE;
                        return Poll::Pending;
                    }

                    // clean up
                    state.phase = Phase::ReadRequest;
                }
                Phase::Disconnect => return Poll::Ready(Ok(())),
            }
        }
    }
}
