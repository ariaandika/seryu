use core::cell::RefCell;
use core::fmt;

use genos::io;

use crate::log::Buffer;

// ===== macros =====

macro_rules! info {
    ($($tt:tt)*) => {{
        use core::fmt::Write;
        let _ = writeln!(&mut crate::log::Stdout, $($tt)*);
    }};
}

macro_rules! error {
    ($($tt:tt)*) => {{
        use core::fmt::Write;
        let _ = writeln!(&mut genos::io::Stderr, $($tt)*);
    }};
}
pub(crate) use error;
pub(crate) use info;

// ===== panic =====

pub fn print_panic(info: &core::panic::PanicInfo) {
    let at = fmt::from_fn(|f| info.location().map_or(Ok(()), |l| write!(f, " at {l}")));
    error!("Thread panicked{at}: {}", info.message());
}

// ===== Stdout =====

static STDOUT_BUF: StdoutBuf = StdoutBuf(RefCell::new(Buffer::empty()));

struct StdoutBuf(RefCell<Buffer>);

// SAFETY: the application is single threaded
#[expect(unsafe_code, reason = "mutating global variable")]
unsafe impl Sync for StdoutBuf {}

pub struct Stdout;

impl Stdout {
    pub fn allocate() {
        STDOUT_BUF.0.replace(Buffer::alloc_static(1024));
    }

    #[expect(unsafe_code, reason = "syscall guarantee")]
    pub fn flush() {
        let mut buffer = STDOUT_BUF.0.borrow_mut();
        let mut bytes = buffer.as_slice();
        while !bytes.is_empty() {
            let write = io::write(&io::Stdout, bytes).expect("`stdout` error");
            if write == 0 {
                break;
            }
            // SAFETY: `write(2)` always returns `write <= buf.len`
            bytes = unsafe { bytes.get_unchecked(write..) };
        }
        buffer.clear();
    }
}

impl fmt::Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        STDOUT_BUF.0.borrow_mut().write(s.as_bytes());
        Ok(())
    }
}
