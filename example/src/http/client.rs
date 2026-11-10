use core::mem::MaybeUninit;
use core::pin::Pin;
use core::task::{Context, Poll, ready};

use seryu::alloc::MmapAlloc;
use seryu::event::Interest;
use seryu::os::Socket;

use crate::error::Error;
use crate::http::read::ReadBuf;
use crate::http::request::RequestData;
use crate::http::write::WriteBuf;
use crate::http::{Request, write};

// ===== Handler =====

pub trait Handler {
    type Future: Future<Output = ()> + 'static;

    fn handle(&self, req: Request) -> Self::Future;
}

// ===== Task =====

#[repr(C)]
pub struct ClientTask {
    state: State,
    handler: MaybeUninit<Box<dyn Future<Output = ()>, MmapAlloc>>,
    request: MaybeUninit<RequestData>,
    read_buf: ReadBuf,
    write_buf: WriteBuf,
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

impl ClientTask {
    pub(super) fn interest(&self) -> Interest {
        self.state.interest
    }

    pub(super) fn set_interest(&mut self, interest: Interest) {
        self.state.interest = interest;
    }

    pub(super) fn socket(&self) -> &Socket {
        &self.state.socket
    }

    pub(super) fn initialize(socket: Socket, out: &mut MaybeUninit<Self>) -> &mut Self {
        unsafe {
            let me = out.as_mut_ptr();
            (&raw mut (*me).state).write(State {
                interest: Interest::READ,
                socket,
                phase: Phase::ReadRequest,
            });
            (*me).read_buf.clear();
            (*me).write_buf.clear();
            out.assume_init_mut()
        }
    }
}

// ===== poll entry point =====

impl ClientTask {
    pub fn poll<H: Handler>(
        self: Pin<&mut Self>,
        handler: &H,
        cx: &mut Context<'_>,
    ) -> Poll<Result<(), Error>> {
        let me = self.get_mut();
        let state = &mut me.state;

        loop {
            match &mut state.phase {
                Phase::ReadRequest => {
                    let Some(request) = RequestData::scan(me.read_buf.as_mut_bytes()) else {
                        match me.read_buf.poll_read(&state.socket)? {
                            Poll::Ready(is_eof) => {
                                if is_eof {
                                    state.phase = Phase::Disconnect;
                                    return Poll::Ready(Ok(()));
                                } else {
                                    continue;
                                }
                            }
                            Poll::Pending => {
                                // register read interest
                                state.interest = state.interest | Interest::READ;
                                return Poll::Pending;
                            }
                        }
                    };
                    RequestData::parse(request, &mut me.request)?;

                    let read = request.len();
                    me.read_buf.advance(read);

                    let request = Request::new(unsafe { me.request.assume_init_ref() });
                    let future = handler.handle(request);

                    me.handler.write(Box::new_in(future, MmapAlloc));
                    state.phase = Phase::Handler;
                }
                Phase::Handler => {
                    unsafe {
                        let fut = Pin::new_unchecked(me.handler.assume_init_mut().as_mut());
                        ready!(fut.poll(cx));
                        me.handler.assume_init_drop();
                    }
                    write::response_writer(&mut me.write_buf)?;
                    state.phase = Phase::WriteResponse;
                }
                Phase::WriteResponse => {
                    if me.write_buf.poll_flush(&state.socket)?.is_pending() {
                        // TODO: sync "write interest" with "epoll write interest"
                        state.interest = state.interest | Interest::WRITE;
                        return Poll::Pending;
                    }
                    state.phase = Phase::ReadRequest;
                }
                Phase::Disconnect => return Poll::Ready(Ok(())),
            }
        }
    }
}
