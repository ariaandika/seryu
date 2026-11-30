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

use crate::client::{ClientManager, handler_fn};
use crate::http::Request;
use crate::io::{IoEvents, IoRegistry};
use crate::runtime::{Runtime, Task};
use crate::server::Server;
use crate::shared::Error;

// global
mod alloc;
mod id;
mod log;

// shared
mod io;
mod shared;

// protocol
mod http;
mod pg;

// application
mod client;
mod server;

// runtime
mod runtime;

fn exit() {
    log::Stdout::flush();
}

fn main() -> Result<(), Error> {
    log::Stdout::allocate();
    IoRegistry::new_strict()?;

    let _ = pg::connect();

    let server = Server::new([127, 0, 0, 1], 4040)?;
    let mut clients = ClientManager::new(handler_fn(request_handler));

    // ===== Runtime =====

    let mut rt = Runtime::new()?;
    let mut io_events = IoEvents::new();

    while rt.run() {
        let Some(event) = io_events.next() else {
            log::Stdout::flush();
            io_events.wait()?;
            continue;
        };

        match Task::from_event(event.data()) {
            Task::Signal => rt.poll_signal(),
            Task::Server => {
                while let Some(socket) = server.poll()? {
                    let _ = clients.add(socket);
                }
            }
            Task::Client(id) => clients.poll(id),
        }
    }

    Ok(())
}

async fn request_handler(request: Request) {
    log::info!("{} {}", ByteStr::new(request.method()), ByteStr::new(request.target()));
    for header in request.headers() {
        log::info!("{header:?}");
    }
}
