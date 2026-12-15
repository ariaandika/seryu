use core::mem::MaybeUninit;
use core::ptr::NonNull;
use core::{hint, slice};

use seryu::h1::{self, ParseError};

const MAX_HEADERS: usize = 24;

// ===== Request =====

pub struct Request {
    // bounded to task lifetime
    data: NonNull<RequestData>,
}

impl Request {
    /// # Safety
    ///
    /// `data` must be valid for the entire lifetime of this struct.
    pub unsafe fn new(data: &RequestData) -> Self {
        Self { data: NonNull::from_ref(data) }
    }

    pub fn method(&self) -> &[u8] {
        unsafe { self.data.as_ref().method.as_ref() }
    }

    pub fn target(&self) -> &[u8] {
        unsafe { self.data.as_ref().target.as_ref() }
    }

    pub fn headers(&self) -> &[h1::Field<'_>] {
        unsafe {
            let me = self.data.as_ref();
            slice::from_raw_parts(&raw const me.headers as _, me.len)
        }
    }
}

// ===== RequestData =====

type RawHeader = (NonNull<[u8]>, NonNull<[u8]>);

#[repr(C)]
pub struct RequestData {
    method: NonNull<[u8]>,
    target: NonNull<[u8]>,
    len: usize,
    headers: [RawHeader; MAX_HEADERS],
}

impl RequestData {
    pub fn read<'a>(
        bytes: &mut &'a [u8],
        request: &'a mut MaybeUninit<RequestData>,
    ) -> Result<Option<&'a mut RequestData>, ParseError> {
        let Some(req_bytes) = Self::scan(bytes) else {
            return Ok(None);
        };
        let Some(req_bytes) = bytes.split_off(..req_bytes.len()) else {
            // SAFETY: `req_bytes` is subset of `bytes`
            unsafe { hint::unreachable_unchecked() }
        };
        Self::parse(req_bytes, request).map(Some)
    }

    fn scan(mut bytes: &[u8]) -> Option<&[u8]> {
        let base = bytes.as_ptr();

        while !read_line(&mut bytes)?.is_empty() {}

        unsafe {
            let read = bytes.as_ptr().offset_from_unsigned(base);
            Some(slice::from_raw_parts(base, read))
        }
    }

    fn parse<'a>(
        mut bytes: &[u8],
        request: &'a mut MaybeUninit<RequestData>,
    ) -> Result<&'a mut RequestData, h1::ParseError> {
        let line = read_line(&mut bytes).ok_or(h1::ParseError::InsufficientBytes)?;

        // parse request
        let req = h1::RequestLine::parse(line)?;
        let ptr = request.as_mut_ptr();
        unsafe {
            (&raw mut (*ptr).method).write(req.method.into());
            (&raw mut (*ptr).target).write(req.target.into());
        }

        // headers
        let len = unsafe { &mut (*ptr).len };
        *len = 0;

        loop {
            // find header line delimiter
            let line = read_line(&mut bytes).ok_or(h1::ParseError::InsufficientBytes)?;
            if line.is_empty() {
                break;
            }
            if *len == MAX_HEADERS {
                return Err(h1::ParseError::ExcessiveHeaders);
            }

            // parse header
            let header = h1::Field::parse(line)?;
            unsafe {
                (&raw mut (*request.as_mut_ptr()).headers)
                    .cast::<RawHeader>()
                    .add(*len)
                    .write((header.name.into(), header.value.into()));
            }

            *len += 1;
        }

        // SAFETY: all fields initialized
        Ok(unsafe { request.assume_init_mut() })
    }
}

fn read_line<'a>(bytes: &mut &'a [u8]) -> Option<&'a [u8]> {
    let line = h1::read_line(bytes)?;
    let Some(line) = bytes.split_off(..line.len() + 1) else {
        // SAFETY: `line` exclude the `\n`, so `line.len() + 1` is in bounds of `bytes`
        unsafe { hint::unreachable_unchecked() }
    };
    let line = match line {
        [line @ .., b'\r', b'\n'] => line,
        [line @ .., b'\n'] => line,
        _ => line,
    };
    Some(line)
}
