#![expect(static_mut_refs)]
use core::alloc::{Allocator, Layout};
use core::fmt;
use core::mem::MaybeUninit;
use core::ptr::NonNull;

use core_alloc::alloc;
use genos::io;

use crate::alloc::Brk;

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

#[cfg_attr(test, expect(unused))]
pub fn print_panic(info: &core::panic::PanicInfo) {
    let at = fmt::from_fn(|f| info.location().map_or(Ok(()), |l| write!(f, " at {l}")));
    error!("Thread panicked{at}: {}", info.message());
}

// ===== Buffer =====

const SIZE: usize = 4096;
static mut STDOUT: MaybeUninit<NonNull<[u8]>> = MaybeUninit::uninit();

// ===== Stdout =====

pub struct Stdout;

impl Stdout {
    const LAYOUT: Layout = Layout::new::<[u8; SIZE]>();
    pub fn allocate() {
        match Brk.allocate(Self::LAYOUT) {
            Ok(ok) => unsafe { STDOUT.write(NonNull::slice_from_raw_parts(ok.cast(), 0)) },
            Err(_) => alloc::handle_alloc_error(Self::LAYOUT),
        };
    }

    pub fn flush() {
        unsafe {
            let buf = STDOUT.assume_init().as_ref();
            let _ = io::write(&io::Stdout, buf);
            STDOUT.write(NonNull::from_ref(&buf[..0]));
        }
    }
}

impl fmt::Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        loop {
            unsafe {
                let ptr = STDOUT.assume_init();
                let rem = SIZE - ptr.len();

                if rem < s.len() {
                    Self::flush();
                    continue;
                }

                ptr.as_ptr()
                    .cast::<u8>()
                    .add(ptr.len())
                    .copy_from_nonoverlapping(s.as_ptr(), s.len());
                STDOUT.write(NonNull::slice_from_raw_parts(ptr.cast(), ptr.len() + s.len()));
                break Ok(());
            }
        }
    }
}
