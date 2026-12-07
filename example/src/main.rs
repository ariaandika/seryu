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
use crate::db::Database;
use crate::http::Request;
use crate::io::{IoEvents, IoRegistry};
use crate::runtime::{Runtime, Task};
use crate::server::Server;
use crate::shared::Error;
use crate::task::{Scheduler, TaskId};

// shared
mod log;
mod shared;
mod task;

// OS
mod alloc;
mod io;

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

    let sched = Scheduler::new();

    // ===== Tasks =====

    let db = Database::new("deuzo", &sched)?;
    let server = Server::new([127, 0, 0, 1], 4040)?;

    let handler = |req| request_handler(req, &db);
    let mut clients = ClientManager::new(handler_fn(handler));

    // ===== Runtime =====

    let mut rt = Runtime::new()?;
    let mut io_events = IoEvents::new();

    while rt.run() {
        let Some(event) = io_events.next() else {
            log::Stdout::flush();
            io_events.wait()?;
            continue;
        };

        let mut poll = |id: TaskId| {
            match Task::from_task_id(id) {
                Task::Signal => rt.poll_signal(),
                Task::Server => {
                    while let Some(socket) = server.poll()? {
                        let _ = clients.add(socket);
                    }
                }
                Task::Client(id) => clients.poll(id),
                Task::Database => db.poll(),
            }
            Ok::<_, Error>(())
        };

        let _ = poll(event.id());

        while let Some(task) = sched.pop_task() {
            let _ = poll(task);
        }
    }

    Ok(())
}

async fn request_handler(request: Request, db: &Database) {
    let Ok(mut conn) = db.acquire().await else {
        return;
    };
    let _ = pg::example(&mut conn).await;

    log::info!("{} {}", ByteStr::new(request.method()), ByteStr::new(request.target()));
    for header in request.headers() {
        log::info!("{header:?}");
    }
}
