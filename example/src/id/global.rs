#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalId(u32);

impl GlobalId {
    pub const fn from_raw(id: u32) -> Self {
        Self(id)
    }
}

pub trait AsGlobalId {
    const GLOBAL_ID: GlobalId;
}
