use core::alloc::{Allocator, Layout};
use core::mem::MaybeUninit;
use core::ptr::NonNull;
use core::{cmp, fmt, ops};

use core_alloc::boxed::Box;

use crate::alloc;

/// Bytes buffer that can be incrementally filled and consumed.
///
/// This is a dynamically sized type, its meant to be used with smart pointer like [`Box`].
///
/// # Use Case
///
/// The initial use case of this is to be used as shared bytes memory. The I/O side can write to the
/// buffer and application side can consume it. The initialized and consumed information are store
/// directly with the bytes memory, not with the pointer.
///
/// In other word, its a channel that sends a chunk of bytes, while maintaining contiguous memory.
///
/// # Memory Layout
///
/// This struct use one contiguous bytes memory, where initialization and consumtion tracked as a
/// length from the start of the memory. As a consequence, the consumed bytes section will
/// eventually grow and reduce the amount of total capacity.
///
/// User of this struct are expected to occasionally "reset" the consumed bytes section to prevent
/// large fragmentation. [`Self::clear`] or [`Self::backshift`] can be used to perform this.
///
/// Additionally, because this struct does not carry the allocator, the buffer will not grow.
pub struct BytesBuf {
    // * Initialized bytes in `self.buf`
    len: usize,
    // * Logically consumed bytes in `self.buf`
    // * `self.off <= self.len`
    off: usize,
    buf: [MaybeUninit<u8>],
}

#[expect(unsafe_code, reason = "`BytesBuf` works with uninitialized bytes")]
impl BytesBuf {
    /// Allocate new [`BytesBuf`] with given capacity and allocator.
    #[inline]
    pub fn allocate<A: Allocator>(capacity: usize, alloc: &A) -> NonNull<Self> {
        let layout = Self::layout(capacity);
        let ptr = alloc::alloc_in(layout, &alloc).cast::<u8>();

        // creating fat pointer of `Self` by `as` casting from slice fat pointer
        let ptr = ptr.cast_slice(capacity).as_ptr() as *mut Self;

        // SAFETY: pointer is valid and non-null
        unsafe {
            (&raw mut (*ptr).len).write(0);
            (&raw mut (*ptr).off).write(0);
            NonNull::new_unchecked(ptr)
        }
    }

    /// Creates new [`BytesBuf`] with given capacity and allocator wrapped in a [`Box`].
    #[inline]
    pub fn new_boxed_in<A: Allocator>(capacity: usize, alloc: A) -> Box<Self, A> {
        // SAFETY:
        // * `Self` is not a zero sized struct
        // * the pointer is obtain directly from given allocator
        // * the layout is fit properly to the allocated memory, see `Self::layout`
        // * all fields are initialized
        unsafe { Box::from_non_null_in(Self::allocate(capacity, &alloc), alloc) }
    }

    /// Returns the bytes that is not yet consumed.
    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        // SAFETY:
        // * `self.off <= self.len <= self.buf.len`
        // * `self.len` represent initialized bytes
        unsafe { self.buf.get_unchecked(self.off..self.len).assume_init_ref() }
    }

    /// Returns the bytes that is not yet consumed.
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        let range = self.off..self.len;
        // SAFETY:
        // * `self.off <= self.len <= self.buf.len`
        // * `self.len` represent initialized bytes
        unsafe { self.buf.get_unchecked_mut(range).assume_init_mut() }
    }

    /// Returns the remaining bytes this buffer can receive.
    #[inline]
    pub fn spare_capacity_mut(&mut self) -> &mut [MaybeUninit<u8>] {
        // SAFETY: `self.len <= self.buf.len`
        unsafe { self.buf.get_unchecked_mut(self.len..) }
    }

    /// Add the amount of initialized bytes.
    ///
    /// This is more practical to use than [`Self::set_len`], where an I/O operation returns the
    /// amount of written bytes, that is returned from [`Self::spare_capacity_mut`].
    ///
    /// # Safety
    ///
    /// * The first `len`-nth bytes returned from [`Self::spare_capacity_mut`] must be initialized.
    /// * The new length must not exceed [`Self::capacity`].
    #[inline]
    pub const unsafe fn add_len(&mut self, len: usize) {
        debug_assert!(
            self.len + len <= self.capacity(),
            "unsafe precondition violated: the new length exceed total capacity"
        );
        self.len += len;
    }

    /// Set the length of the initialized bytes.
    ///
    /// # Safety
    ///
    /// * The first `len`-nth bytes must be initialized.
    /// * The new length must not exceed [`Self::capacity`].
    #[inline]
    pub const unsafe fn set_len(&mut self, len: usize) {
        debug_assert!(
            len <= self.capacity(),
            "unsafe precondition violated: the new length exceed total capacity"
        );
        self.len = len;
    }

    /// Write bytes to this buffer, returns the length of bytes written.
    ///
    /// If the `bytes` is larger than the remaining capacity, it partially copied, and the returned
    /// length is less than the `bytes` length.
    #[inline]
    pub fn write(&mut self, bytes: &[u8]) -> usize {
        // SAFETY: `self.len <= self.buf.len`
        let spare = unsafe { self.buf.as_mut_ptr().add(self.len).cast::<u8>() };
        let write = bytes.len().min(self.buf.len() - self.len);
        // SAFETY:
        // * `write = cmp::min(bytes.len, self.remaining)`
        // * `self` is exclusively referenced, it cannot overlap with `bytes`
        unsafe { spare.copy_from_nonoverlapping(bytes.as_ptr(), write) };
        self.len += write;
        write
    }

    /// Move the bytes backward.
    ///
    /// This can be used to reduce fragmentation by reusing the consumed bytes section.
    #[inline]
    pub fn backshift(&mut self) {
        let remaining = self.len - self.off;
        if remaining != 0 {
            let ptr = self.buf.as_mut_ptr();

            // [------capacity-------]
            // [--------len-------   ]

            if remaining <= self.off {
                // before:
                // [---off---            ]
                // [         ---rem---   ]
                // after:
                // [---rem---            ]
                // two `rem` does not overlap

                // SAFETY: pointer is within capacity, and is nonoverlapping
                unsafe { ptr.copy_from_nonoverlapping(ptr.add(self.off), remaining) };
            } else {
                // before:
                // [--off--              ]
                // [       ----rem----   ]
                // after:
                // [----rem----          ]
                // two `rem` does overlap

                // SAFETY: pointer is within capacity
                unsafe { ptr.copy_from(ptr.add(self.off), remaining) };
            }
        }
        self.len = remaining;
        self.off = 0;
    }
}

impl BytesBuf {
    fn layout(len: usize) -> Layout {
        Layout::array::<u8>(len)
            .and_then(|ly| ly.extend(Layout::new::<[usize; 2]>()))
            .unwrap_or_else(|_| alloc::layout_array_overflow(Layout::new::<u8>(), len))
            .0
            .pad_to_align()
    }

    /// Returns the total amount of bytes this buffer can contains.
    #[inline]
    pub const fn capacity(&self) -> usize {
        self.buf.len()
    }

    /// Consume the first `len`-th bytes.
    ///
    /// Consumed bytes will not be returned when accessing the underlying bytes.
    ///
    /// The amount of bytes consumed is clamped to the length of initialized bytes.
    #[inline]
    pub fn consume(&mut self, len: usize) {
        self.off = cmp::min(self.off + len, self.len);
    }

    /// Set the buffer length to zero.
    ///
    /// This also remove the consumed bytes section. removing fragmentation, reclaiming back
    /// capacity.
    #[inline]
    pub const fn clear(&mut self) {
        self.len = 0;
        self.off = 0;
    }
}

impl AsRef<[u8]> for BytesBuf {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl AsMut<[u8]> for BytesBuf {
    #[inline]
    fn as_mut(&mut self) -> &mut [u8] {
        self.as_mut_slice()
    }
}

impl ops::Deref for BytesBuf {
    type Target = [u8];

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl ops::DerefMut for BytesBuf {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_mut_slice()
    }
}

impl fmt::Debug for BytesBuf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().fmt(f)
    }
}
