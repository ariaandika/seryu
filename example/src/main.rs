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

use crate::alloc::Shared;
use crate::client::{ClientManager, handler_fn};
use crate::db::{Database, DbHandle};
use crate::error::Error;
use crate::http::Request;
use crate::io::{IoEvents, IoRegistry};
use crate::runtime::{Runtime, Task};
use crate::server::Server;
use crate::task::{Context, Scheduler};

// general
mod alloc;
mod cell;
mod error;
mod io;
mod log;
mod shared;

// shared
mod task;

// protocol
mod http;
mod pg;

// tasks
mod client;
mod db;
mod server;

// runtime
mod runtime;

fn exit() {
    log::Stdout::flush();
}

fn main() -> Result<(), Error> {
    log::Stdout::allocate();
    IoRegistry::new_strict()?;

    // ===== Startup =====

    let mut db = Database::new(Shared::from_static("deuzo"));
    let server = Server::new([127, 0, 0, 1], 4040)?;

    let db_handle = db.handle();
    let handler = |req| request_handler(req, db_handle.clone());
    let mut clients = ClientManager::new(handler_fn(handler));

    // ===== Runtime =====

    let sched = Scheduler::new();
    let mut rt = Runtime::new()?;
    let mut io_events = IoEvents::new();

    while rt.run() {
        let task = match sched.pop_task() {
            Some(task) => task,
            None => match io_events.next() {
                Some(ev) => ev.id(),
                None => {
                    log::Stdout::flush();
                    io_events.wait()?;
                    continue;
                }
            },
        };
        let mut cx = Context::new(task, &sched);
        match Task::from_task_id(task) {
            Task::Signal => rt.poll_signal(),
            Task::Server => {
                while let Some(socket) = server.poll()? {
                    let _ = clients.add(socket);
                }
            }
            Task::Client(id) => clients.poll(id, &mut cx),
            Task::Database(id) => db.drive(id, &mut cx),
        }
    }

    Ok(())
}

async fn request_handler(request: Request, db: DbHandle) {
    let mut conn = db.acquire().await;
    let _ = pg::example(&mut conn).await;

    log::info!("{} {}", ByteStr::new(request.method()), ByteStr::new(request.target()));
    for header in request.headers() {
        log::info!("{header:?}");
    }
}
