use core::task::Poll::Ready;

use seryu::event::Interest;
use seryu::os::{Signal, Signo};

use crate::io::IoRegistry;
use crate::log;
use crate::shared::{Result, TaskId};

/// (signal, display, keep_run)
static SIGNALS: [(Signo, &str, bool); 7] = [
    (Signo::INT, "SIGINT", false),
    (Signo::HUP, "SIGHUP", false),
    (Signo::TERM, "SIGTERM", false),
    (Signo::QUIT, "SIGQUIT", false),
    (Signo::PIPE, "SIGPIPE", true),
    (Signo::USR1, "SIGUSR1", true),
    (Signo::USR2, "SIGUSR2", true),
];

fn setup_signalfd() -> Result<Signal> {
    let signal = Signal::new(SIGNALS.iter().map(|e| e.0))?;
    IoRegistry::get().add(&signal, Interest::READ, TaskId::new_static::<Signal>())?;
    Ok(signal)
}

pub struct Runtime {
    signal: Signal,
    run: bool,
}

impl Runtime {
    pub fn new() -> Result<Self> {
        let signal = setup_signalfd()?;
        Ok(Self { signal, run: true })
    }

    pub fn run(&self) -> bool {
        self.run
    }

    pub fn poll_signal(&mut self) {
        let Ready(res) = self.signal.poll_read() else { return };
        match res {
            Ok(sig) => match SIGNALS.iter().find(|e| e.0 == sig.signo()) {
                Some((_, sig, keep_run)) => {
                    log::info!("{sig} received");
                    self.run = *keep_run;
                }
                None => log::error!("Unknown signal ({sig:?}) received"),
            },
            Err(err) => log::error!("failed to read signalfd: {err}"),
        }
    }
}
