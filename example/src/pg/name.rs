use core::cell::Cell;
use core::{fmt, ptr};

/// Smallest unit of an object name.
pub type Buf = u32;

// ===== Name =====

/// Compact object name.
pub trait Name: Sized {
    const MARKER: u8;

    /// Create this type from [`Buf`].
    ///
    /// # Safety
    ///
    /// `buf` must be valid UTF-8.
    unsafe fn from_buf(buf: Buf) -> Self;
}

// ===== Generator =====

pub struct NameGen(Cell<Buf>);

impl NameGen {
    pub const fn new() -> Self {
        Self(Cell::new(Buf::from_ne_bytes(*b"\x00000")))
    }

    fn next_value(&self, marker: u8) -> Buf {
        let s = self.0.get();
        let mut sb = s.swap_bytes().to_ne_bytes();
        for byte in sb.iter_mut().take(size_of::<Buf>() - 1) {
            *byte += 1;
            if *byte <= b'9' {
                break;
            }
            *byte = b'0';
        }
        self.0.set(Buf::from_ne_bytes(sb).swap_bytes());
        s | u32::from_ne_bytes([marker, 0xff, 0xff, 0xff])
    }

    pub fn next<N: Name>(&self) -> N {
        unsafe { N::from_buf(self.next_value(N::MARKER)) }
    }
}

// ===== Names =====

macro_rules! def_name {
    ($($vis:vis struct $name:ident<$mark:literal>(Buf);)*) => {$(
        #[derive(Clone)]
        #[repr(transparent)]
        pub struct $name(Buf);

        impl $name {
            pub const fn as_str(&self) -> &str {
                debug_assert!(self.0.to_ne_bytes().is_ascii());
                // SAFETY: `self` is transparent over `Buf`, and is always valid utf-8
                unsafe { &*(ptr::slice_from_raw_parts(self, size_of::<Buf>()) as *const str) }
            }
        }
        impl Name for $name {
            const MARKER: u8 = $mark;

            unsafe fn from_buf(value: Buf) -> Self {
                // here, caller guarantee valid utf-8
                Self(value)
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.as_str().fmt(f)
            }
        }
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.as_str().fmt(f)
            }
        }
    )*};
}
def_name! {
    pub struct StmtName<b'S'>(Buf);
    pub struct PortalName<b'P'>(Buf);
}
