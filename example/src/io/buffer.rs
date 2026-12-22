use core::alloc::Allocator;
use core::mem::MaybeUninit;

use core_alloc::boxed::Box;
use seryu::event::Event as event;

use crate::alloc::StaticAlloc;
use crate::io::{Event, IoRegistry};
use crate::shared::Result;

pub struct IoEvents<A: Allocator = StaticAlloc> {
    buf: Box<[MaybeUninit<event>], A>,
    len: usize,
    off: usize,
}

impl IoEvents {
    pub fn new() -> Self {
        Self::new_in(StaticAlloc)
    }
}

impl<A: Allocator> IoEvents<A> {
    pub fn new_in(alloc: A) -> Self {
        let buf = Box::new_uninit_slice_in(256, alloc);
        Self { buf, len: 0, off: 0 }
    }

    pub fn next(&mut self) -> Option<Event> {
        if self.off == self.len {
            return None;
        }
        let ev = unsafe { self.buf.get_unchecked(self.off).assume_init_read() };
        self.off += 1;
        Some(Event::from_raw(ev))
    }

    pub fn wait(&mut self) -> Result<()> {
        self.len = IoRegistry::get().wait(&mut self.buf)?;
        self.off = 0;
        Ok(())
    }
}
