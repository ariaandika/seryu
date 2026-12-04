use core::ffi::CStr;
use core::mem::MaybeUninit;
use core::task::Poll;
use core::{error, fmt};

use genos::fd::{AsFd, BorrowedFd};
use genos::net::{Socket as socket, opt};
use genos::{arch, io, net, sys};

use crate::os::{ReadError, SockAddr, WriteError};

#[derive(Debug)]
#[repr(transparent)]
pub struct Socket(socket);

impl AsFd for Socket {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

impl Socket {
    pub const UNIX: net::Family = socket::UNIX;
    pub const INET: net::Family = socket::INET;

    #[inline]
    pub fn new(domain: net::Family) -> Result<Self, SocketError> {
        Ok(Self(socket::create(domain, socket::STREAM, socket::CLOEXEC | socket::NONBLOCK)?))
    }

    #[inline]
    pub fn connect<A: SockAddr>(&self, addr: &A) -> Poll<Result<(), SocketError>> {
        match self.0.connect(addr.as_sockaddr(), addr.addrlen()) {
            Ok(()) => Poll::Ready(Ok(())),
            Err(err) => match err.code() {
                sys::ErrCode::EINPROGRESS | sys::ErrCode::EALREADY | sys::ErrCode::EAGAIN => {
                    Poll::Pending
                }
                sys::ErrCode::EISCONN => Poll::Ready(Ok(())),
                _ => Poll::Ready(Err(err.into())),
            },
        }
    }

    #[inline]
    pub fn bind<A: SockAddr>(&self, addr: &A) -> Result<(), SocketError> {
        self.0
            .bind(addr.as_sockaddr(), addr.addrlen())
            .map_err(<_>::into)
    }

    #[inline]
    pub fn as_raw(&self) -> &socket {
        &self.0
    }

    #[inline]
    pub fn unix_addr(path: &CStr) -> net::SockAddrUn {
        net::SockAddrUn::from_path(path.into())
    }

    #[inline]
    pub fn inet_addr(addr: [u8; 4], port: u16) -> net::SockAddrIn {
        net::SockAddrIn::new(port.swap_bytes(), u32::from_ne_bytes(addr))
    }

    #[inline]
    pub fn bind_tcp(addr: [u8; 4], port: u16) -> Result<Socket, SocketError> {
        let socket = Self::new(socket::INET)?;
        let opt = opt::from_bool(true);

        socket
            .as_raw()
            .setopt(opt::REUSEADDR, opt::SOCKET, opt.as_value(), opt.size())?;
        socket.bind(&Self::inet_addr(addr, port))?;
        socket.as_raw().listen(-1)?;
        Ok(socket)
    }
}

impl Socket {
    #[inline]
    pub fn poll_read(&self, buf: &mut [MaybeUninit<u8>]) -> Poll<Result<usize, ReadError>> {
        self.would_block(|s| io::read(s, buf))
    }

    #[inline]
    pub fn poll_write(&self, buf: &[u8]) -> Poll<Result<usize, WriteError>> {
        self.would_block(|s| io::write(s, buf))
    }

    #[inline]
    pub fn poll_accept(&self) -> Poll<Result<Socket, sys::Error<arch::sys_accept4>>> {
        self.would_block(|s| {
            s.accept(None, None, socket::CLOEXEC | socket::NONBLOCK)
                .map(Self)
        })
    }

    fn would_block<T, E, F: FnOnce(&socket) -> Result<T, sys::Error<E>>>(
        &self,
        f: F,
    ) -> Poll<Result<T, sys::Error<E>>> {
        match f(&self.0) {
            Ok(ok) => Poll::Ready(Ok(ok)),
            Err(err) => match err.code() {
                sys::ErrCode::EAGAIN | sys::ErrCode::EWOULDBLOCK => Poll::Pending,
                _ => Poll::Ready(Err(err)),
            },
        }
    }
}

// ===== Error =====

#[derive(Debug)]
pub enum SocketError {
    Create(sys::Error<arch::sys_socket>),
    Connect(sys::Error<arch::sys_connect>),
    Bind(sys::Error<arch::sys_bind>),
    Listen(sys::Error<arch::sys_listen>),
    GetSockOpt(sys::Error<arch::sys_getsockopt>),
    SetSockOpt(sys::Error<arch::sys_setsockopt>),
}

impl error::Error for SocketError {}

macro_rules! impl_from {
    ($($v:ident(sys::Error<arch::$err:ident>),)*) => {
        $(
            impl From<sys::Error<arch::$err>> for SocketError {
                fn from(v: sys::Error<arch::$err>) -> Self {
                    Self::$v(v)
                }
            }
        )*
        impl fmt::Display for SocketError {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    $(Self::$v(e) => e.fmt(f)),*
                }
            }
        }
    };
}

impl_from! {
    Create(sys::Error<arch::sys_socket>),
    Connect(sys::Error<arch::sys_connect>),
    Bind(sys::Error<arch::sys_bind>),
    Listen(sys::Error<arch::sys_listen>),
    GetSockOpt(sys::Error<arch::sys_getsockopt>),
    SetSockOpt(sys::Error<arch::sys_setsockopt>),
}
