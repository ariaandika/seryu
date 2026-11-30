use core::mem;

use seryu::os::Signal;

use crate::client::ClientId;
use crate::id::{AsGlobalId, GlobalId};
use crate::io::EventId;
use crate::server::Server;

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

    pub fn from_event(event_id: EventId) -> Self {
        unsafe { mem::transmute(event_id) }
    }
}

impl AsGlobalId for Signal {
    const GLOBAL_ID: GlobalId = GlobalId::from_raw(Task::Signal.discriminant());
}

impl AsGlobalId for Server {
    const GLOBAL_ID: GlobalId = GlobalId::from_raw(Task::Server.discriminant());
}

impl AsGlobalId for ClientId {
    const GLOBAL_ID: GlobalId =
        GlobalId::from_raw(Task::Client(ClientId::from_idx(0)).discriminant());
}
