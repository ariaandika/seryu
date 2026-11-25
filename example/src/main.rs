#![no_std]
#![no_main]
#![allow(clippy::module_inception)]
// fallible allocation, Box::new_uninit_slice_in
#![feature(allocator_ext)]
// MaybeUninit::transpose
#![feature(maybe_uninit_uninit_array_transpose)]
// ByteStr
#![feature(byte_str)]

extern crate alloc as core_alloc;

use core::byte_str::ByteStr;

use seryu::event::Interest;
use seryu::os::Signal;

use crate::alloc::{Box, Brk};
use crate::app::{EventKind, Rt, Server};
use crate::client::{ClientManager, handler_fn};
use crate::http::Request;
use crate::shared::Error;

macro_rules! eprintln {
    ($($tt:tt)*) => {
        crate::log::error!($($tt)*)
    };
}

// shared
mod alloc;
mod log;
mod shared;

// protocol
mod http;
mod pg;

// application
mod app;
mod client;

fn main() -> Result<(), Error> {
    let _ = pg::connect();

    // buffer
    let mut events = Box::new_uninit_slice_in(128, Brk);

    // ===== Domain =====

    let signal = Signal::new_term()?;
    let mut server = Server::new([127, 0, 0, 1], 4040)?;
    let mut clients = ClientManager::new(handler_fn(request_handler));

    let rt = Rt::new()?;
    rt.poll.add(&signal, Interest::READ, EventKind::Signal)?;
    rt.poll.add(&server, Interest::READ, EventKind::Listener)?;
    rt.setup();

    loop {
        // ===== Wait for Events =====
        let events = rt.poll.wait(&mut events)?;

        // ===== Schedule Tasks =====
        for event in events {
            match event.data() {
                EventKind::Listener => server.execute(&mut clients),
                EventKind::Client(id) => clients.poll(id),
                EventKind::Signal => return Ok(()),
            }
        }

        log::Stdout::flush();
    }
}

async fn request_handler(request: Request) {
    log::info!("{} {}", ByteStr::new(request.method()), ByteStr::new(request.target()));
    for header in request.headers() {
        log::info!("{header:?}");
    }
}
