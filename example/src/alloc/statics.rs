use core::alloc::{AllocError, Allocator, GlobalAlloc, Layout};
use core::mem::MaybeUninit;
use core::ptr::{self, NonNull};
use core::{ffi, fmt, marker, ops};

use genos::mem;
use seryu::alloc;

// ===== StaticAlloc =====

fn brk(val: *mut ffi::c_void) -> NonNull<ffi::c_void> {
    // SAFETY: this the only place where `brk` being used
    unsafe { mem::brk(val) }
}

#[derive(Debug, Clone, Copy)]
pub struct StaticAlloc;

impl StaticAlloc {
    pub const fn new_global() -> Self {
        Self
    }
}

#[expect(unsafe_code, reason = "impl Allocator for StaticAlloc")]
unsafe impl Allocator for StaticAlloc {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let og = brk(0 as _);
        let pad = og.align_offset(layout.align());

        let total = layout.size() + pad;
        let res = brk(unsafe { og.add(total) }.as_ptr());

        if res == og {
            return Err(AllocError);
        }
        Ok(unsafe { og.add(pad).cast().cast_slice(layout.size()) })
    }

    unsafe fn deallocate(&self, _: NonNull<u8>, _: Layout) {}
}

#[expect(unsafe_code, reason = "impl GlobalAlloc for StaticAlloc")]
unsafe impl GlobalAlloc for StaticAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match Self::allocate(self, layout) {
            Ok(ok) => ok.as_ptr().cast(),
            Err(_) => ptr::null_mut(),
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if let Some(ptr) = NonNull::new(ptr) {
            unsafe { Self::deallocate(self, ptr, layout) };
        }
    }
}

// ===== StaticRef =====

/// A statically allocated, shared value.
///
/// Note that the inner value will never be dropped automatically.
pub struct StaticRef<T: ?Sized> {
    ptr: NonNull<T>,
    phantom: marker::PhantomData<T>,
}

impl<T: ?Sized> StaticRef<T> {
    pub fn new(value: T) -> Self
    where
        T: Sized,
    {
        Self::new_in(value, StaticAlloc)
    }

    pub fn new_in<A: Allocator>(value: T, alloc: A) -> Self
    where
        T: Sized,
    {
        Static::new_in(value, alloc).freeze()
    }

    fn from_raw(ptr: NonNull<T>) -> Self {
        Self { ptr, phantom: marker::PhantomData }
    }

    #[expect(unsafe_code, reason = "`StaticRef` pointer wrapper")]
    fn get(&self) -> &T {
        // SAFETY: allocation is static, only shared reference is exposed
        unsafe { self.ptr.as_ref() }
    }
}

impl<T: ?Sized> Copy for StaticRef<T> {}

impl<T: ?Sized> Clone for StaticRef<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: ?Sized> ops::Deref for StaticRef<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.get()
    }
}

impl<T: ?Sized + fmt::Debug> fmt::Debug for StaticRef<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        T::fmt(self, f)
    }
}

// ===== Handle =====

/// A statically allocated, exclusively owned value.
///
/// Note that the inner value will never be dropped automatically.
pub struct Static<T: ?Sized> {
    ptr: NonNull<T>,
    phantom: marker::PhantomData<T>,
}

#[expect(unsafe_code, reason = "`Static` pointer wrapper")]
impl<T: ?Sized> Static<T> {
    pub fn new_in<A: Allocator>(value: T, alloc: A) -> Self
    where
        T: Sized,
    {
        let ptr = alloc::alloc_in(Layout::new::<T>(), &alloc).cast();
        // SAFETY: allocation success, thus its valid pointer
        unsafe { ptr.write(value) };
        Self::from_raw(ptr)
    }

    fn get(&self) -> &T {
        // SAFETY: `ptr` always valid
        unsafe { self.ptr.as_ref() }
    }

    fn get_mut(&mut self) -> &mut T {
        // SAFETY: `ptr` always valid, and its exclusively owned
        unsafe { self.ptr.as_mut() }
    }
}

impl<T: ?Sized> Static<T> {
    pub fn new_uninit_slice_in<A: Allocator>(len: usize, alloc: A) -> Static<[MaybeUninit<T>]>
    where
        T: Sized,
    {
        let Ok(layout) = Layout::array::<T>(len) else {
            alloc::layout_array_overflow(Layout::new::<T>(), len);
        };
        let ptr = alloc::alloc_in(layout, &alloc).cast::<MaybeUninit<T>>();
        Static::from_raw(ptr.cast_slice(len))
    }

    fn from_raw(ptr: NonNull<T>) -> Self {
        Self { ptr, phantom: marker::PhantomData }
    }

    pub fn into_raw(self) -> NonNull<T> {
        self.ptr
    }

    pub fn freeze(self) -> StaticRef<T> {
        StaticRef::from_raw(self.ptr)
    }
}

impl<T> Static<[T]> {
    pub fn new_uninit_slice(len: usize) -> Static<[MaybeUninit<T>]> {
        Static::new_uninit_slice_in(len, StaticAlloc)
    }
}

impl<T: ?Sized> ops::Deref for Static<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.get()
    }
}

impl<T: ?Sized> ops::DerefMut for Static<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.get_mut()
    }
}

impl<T: ?Sized + fmt::Debug> fmt::Debug for Static<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        T::fmt(self, f)
    }
}
