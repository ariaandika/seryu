use crate::h1::matches;

/// Read a delimited line.
///
/// This will search for `'\n'`, split it, then returns the first line, excluding the delimiter.
///
/// Additionally, if non-ASCII byte is found, it will be treated as delimiter. This is intended to
/// fail at the parsing phase, instead of checks for either invalid byte or insufficient byte.
#[inline]
pub fn read_line(bytes: &[u8]) -> Option<&[u8]> {
    matches::find::<b'\n'>(bytes)
}
