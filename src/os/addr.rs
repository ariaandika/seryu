use genos::net;

pub trait SockAddr {
    fn as_sockaddr(&self) -> &net::SockAddr;

    fn addrlen(&self) -> net::Socklen;
}

impl SockAddr for net::SockAddrUn {
    #[inline]
    fn as_sockaddr(&self) -> &net::SockAddr {
        net::SockAddrUn::as_sockaddr(self)
    }

    #[inline]
    fn addrlen(&self) -> net::Socklen {
        net::SockAddrUn::addrlen(self)
    }
}

impl SockAddr for net::SockAddrIn {
    #[inline]
    fn as_sockaddr(&self) -> &net::SockAddr {
        net::SockAddrIn::as_sockaddr(self)
    }

    #[inline]
    fn addrlen(&self) -> net::Socklen {
        net::SockAddrIn::addrlen(self)
    }
}
