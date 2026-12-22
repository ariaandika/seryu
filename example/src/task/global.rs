#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct GlobalId(u32);

pub trait AsGlobalId {
    const GLOBAL_ID: GlobalId;
}
