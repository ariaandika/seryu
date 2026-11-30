use core::mem;

use seryu::event::EventData;

use crate::id::{AsGlobalId, GlobalId};

#[derive(Debug)]
#[repr(C, align(8))]
pub struct EventId {
    pub global_id: GlobalId,
    pub runtime_id: u32,
}

impl EventId {
    pub fn new<G: AsGlobalId>(runtime_id: u32) -> Self {
        Self { global_id: G::GLOBAL_ID, runtime_id }
    }
}

impl EventData for EventId {
    fn from_raw(raw: u64) -> Self {
        unsafe { mem::transmute(raw) }
    }

    fn into_raw(self) -> u64 {
        unsafe { mem::transmute(self) }
    }
}
