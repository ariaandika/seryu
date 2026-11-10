use core::{error, fmt};

// ===== Out Of Capacity =====

/// An error that occur when remaining buffer capacity is not enough to perform an operation.
#[derive(Debug)]
pub struct OutOfCapacity;

impl error::Error for OutOfCapacity {}

impl fmt::Display for OutOfCapacity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not enough remaining capacity")
    }
}
