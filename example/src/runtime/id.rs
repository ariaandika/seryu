use core::mem;

use seryu::event::EventData;
use seryu::os::Signal;

use crate::client::ClientId;
use crate::server::Server;
use crate::shared::{AsGlobalId, GlobalId};

// ===== AsGlobalId =====

impl AsGlobalId for Signal {
    const GLOBAL_ID: GlobalId = Task::Signal.to_global_id();
}

impl AsGlobalId for Server {
    const GLOBAL_ID: GlobalId = Task::Server.to_global_id();
}

impl AsGlobalId for ClientId {
    const GLOBAL_ID: GlobalId = Task::Client(ClientId::from_idx(0)).to_global_id();
}

// ===== Task =====

#[derive(Debug, Clone, Copy)]
#[repr(u32, align(8))]
pub enum Task {
    Signal,
    Server,
    Client(ClientId),
}

impl Task {
    const fn discriminant(&self) -> u32 {
        // see `core::mem::discriminant`
        //
        // SAFETY: Because `Self` is marked `repr(u32)`, its layout is a `repr(C)` `union`
        // between `repr(C)` structs, each of which has the `u32` discriminant as its first
        // field, so we can read the discriminant without offsetting the pointer.
        unsafe { *(self as *const Self).cast::<u32>() }
    }

    const fn to_global_id(self) -> GlobalId {
        // SAFETY: `GlobalId` is `#[repr(transparent)]` over `u32`
        unsafe { mem::transmute(self.discriminant()) }
    }
}

impl EventData for Task {
    fn from_raw(raw: u64) -> Self {
        // SAFETY:
        // * `IoRegistry` uses `TaskId` as the event data
        // * `TaskId` and `Task` have the exact same memory and semantic representation
        unsafe { mem::transmute(raw) }
    }

    fn into_raw(self) -> u64 {
        unreachable!("`Task` is not for registrating io event")
    }
}
