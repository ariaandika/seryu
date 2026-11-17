use core::mem::MaybeUninit;

use core_alloc::boxed::Box;
use seryu::alloc::MmapAlloc;

use crate::http::RequestData;

pub const READ_CAP: usize = 2048;
pub const WRITE_CAP: usize = 2048;

pub const DATA_CAP: usize = 2048 * 2;
pub const HANDLER_CAP: usize = DATA_CAP - size_of::<RequestData>();

// ===== Buffer =====

pub type BufferHandle = Box<Buffer, MmapAlloc>;

/// Client Memory Layout.
///
/// * Read: 2KB
/// * Write: 2KB
/// * Handler: 4KB
pub struct Buffer {
    pub read_buf: [MaybeUninit<u8>; READ_CAP],
    pub write_buf: [MaybeUninit<u8>; WRITE_CAP],
    pub req_buf: MaybeUninit<RequestData>,
    pub _handler_buf: [MaybeUninit<u8>; HANDLER_CAP],
}

impl Buffer {
    pub fn new() -> BufferHandle {
        // SAFETY: all fields are `MaybeUninit`, and no padding
        unsafe { Box::new_uninit_in(MmapAlloc).assume_init() }
    }
}
