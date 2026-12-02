use core::mem;

use crate::shared::{AsGlobalId, GlobalId};

#[derive(Debug, Clone, Copy)]
#[repr(C, align(8))]
pub struct TaskId {
    global_id: GlobalId,
    runtime_id: u32,
}

impl TaskId {
    pub const fn new_static<Id: AsGlobalId>() -> Self {
        Self::from_part(Id::GLOBAL_ID, 0)
    }

    pub fn new<Id: AsGlobalId + Into<u32>>(id: Id) -> Self {
        Self::from_part(Id::GLOBAL_ID, id.into())
    }

    const fn from_part(global_id: GlobalId, runtime_id: u32) -> Self {
        Self { global_id, runtime_id }
    }

    pub const fn from_raw(raw: u64) -> Self {
        // SAFETY: both type is copy and same size/align
        unsafe { mem::transmute(raw) }
    }

    pub const fn to_raw(self) -> u64 {
        // SAFETY: both type is copy and same size/align
        unsafe { mem::transmute(self) }
    }
}
