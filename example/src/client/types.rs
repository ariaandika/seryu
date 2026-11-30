// ===== ClientId =====

#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct ClientId(u32);

impl ClientId {
    pub const fn from_idx(idx: usize) -> Self {
        if idx > u32::MAX as _ {
            panic!("index out of bounds for ClientId")
        }
        Self(idx as _)
    }

    pub const fn to_idx(self) -> usize {
        self.0 as usize
    }
}

impl From<ClientId> for u32 {
    fn from(value: ClientId) -> Self {
        value.0
    }
}
