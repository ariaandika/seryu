#![feature(
    allocator_ext, // fallible allocation, Box::new_uninit_slice_in
    maybe_uninit_uninit_array_transpose, // MaybeUninit::transpose
)]
#![allow(clippy::module_inception)]
extern crate alloc;

use alloc::boxed::Box;

use seryu::os::Signal;

use crate::app::{Brk, EventKind, Rt, Server};
use crate::client::{ClientManager, handler_fn};
use crate::http::Request;
use crate::shared::Error;

// shared
mod error {
    pub use super::shared::Error;
}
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
    rt.poll.add(&signal, EventKind::Signal)?;
    rt.poll.add(&server, EventKind::Listener)?;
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
    }
}

async fn request_handler(request: Request) {
    println!(
        "{} {}",
        String::from_utf8_lossy(request.method()),
        String::from_utf8_lossy(request.target())
    );
    for header in request.headers() {
        println!("{header:?}");
    }
}
