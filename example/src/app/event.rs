use core::mem;

use seryu::event::EventData;

use crate::app::TaskId;

// ===== EventKind =====

/// Event data.
#[derive(Clone, Copy)]
pub enum EventKind {
    Listener,
    Client(TaskId),
    Signal,
}

impl EventData for EventKind {
    fn from_raw(raw: u64) -> Self {
        unsafe { mem::transmute(raw) }
    }

    fn into_raw(self) -> u64 {
        unsafe { mem::transmute(self) }
    }
}
