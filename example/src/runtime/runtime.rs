use core::mem;

use seryu::event::Interest;
use seryu::os::Signal;

use crate::io::{EventId, IoRegistry};
use crate::shared::Result;

pub struct Runtime {
    run: bool,
}

impl Runtime {
    pub fn run(&self) -> bool {
        self.run
    }

    pub fn new() -> Result<Self> {
        let signal = Signal::new_term()?;
        IoRegistry::get().add(&signal, Interest::READ, EventId::new::<Signal>(0))?;
        mem::forget(signal);

        Ok(Self { run: true })
    }

    pub fn poll_signal(&mut self) {
        self.run = false;
    }
}
