#![allow(unsafe_op_in_unsafe_fn)]
use core::alloc::{GlobalAlloc, Layout};
use core::arch::{asm, naked_asm};
use core::ffi::{c_int, c_void};
use core::marker::PhantomPinned;
use core::ops;

use genos::env::Stack;
use genos::{arch, process};
use seryu::event::Epoll;

use crate::shared::Error;

// ===== Rt =====

pub struct Rt {
    pub poll: Epoll,
    _p: PhantomPinned,
}

impl Rt {
    pub fn new() -> Result<Self, Error> {
        Ok(Self { poll: Epoll::new()?, _p: PhantomPinned })
    }

    pub fn setup(&self) {
        unsafe { arch::wrgsbase(self as *const _ as u64) };
    }
}

// ===== GlobalRt =====

#[derive(Debug, Clone, Copy)]
pub struct GlobalRt;

impl ops::Deref for GlobalRt {
    type Target = Rt;

    fn deref(&self) -> &Self::Target {
        unsafe { &mut *(arch::rdgsbase() as *mut _) }
    }
}

// ===== entrypoint =====

#[unsafe(naked)]
#[unsafe(no_mangle)]
unsafe extern "C" fn _start() -> ! {
    naked_asm!(
        "mov rdi, rsp",
        "push rbp",
        "jmp {}",
        sym init,
    )
}

unsafe extern "C" fn init(_stack: &Stack) -> ! {
    crate::log::Stdout::allocate();
    exit(crate::main().is_err() as i32);
}

fn exit(status: i32) -> ! {
    crate::log::Stdout::deallocate();
    process::exit(status)
}

#[cfg(not(test))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    exit(101);
}

#[unsafe(no_mangle)]
fn rust_eh_personality() {}

// ===== global allocator =====

#[global_allocator]
static ALLOC: NoopAlloc = NoopAlloc;

struct NoopAlloc;

unsafe impl GlobalAlloc for NoopAlloc {
    unsafe fn alloc(&self, _layout: Layout) -> *mut u8 {
        unimplemented!()
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        unimplemented!()
    }
}

// ===== compiler-bultins =====

#[unsafe(no_mangle)]
unsafe extern "C" fn memset(mut dest: *mut c_void, c: c_int, count: usize) -> *mut c_void {
    let c = c as u8;

    let c = c as u64 * 0x0101_0101_0101_0101;
    let (pre_byte_count, qword_count, byte_count) = rep_param(dest, count);
    // Separating the blocks gives the compiler more freedom to reorder instructions.
    asm!(
        "rep stosb",
        inout("ecx") pre_byte_count => _,
        inout("rdi") dest => dest,
        in("rax") c,
        options(nostack, preserves_flags)
    );
    asm!(
        "rep stosq",
        inout("rcx") qword_count => _,
        inout("rdi") dest => dest,
        in("rax") c,
        options(nostack, preserves_flags)
    );
    asm!(
        "rep stosb",
        inout("ecx") byte_count => _,
        inout("rdi") dest => _,
        in("rax") c,
        options(nostack, preserves_flags)
    );
    dest
}

#[unsafe(no_mangle)]
// unsafe extern "C" fn memcpy(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
unsafe extern "C" fn memcpy(
    mut dest: *mut c_void,
    mut src: *const c_void,
    count: usize,
) -> *mut c_void {
    let (pre_byte_count, qword_count, byte_count) = rep_param(dest, count);
    // Separating the blocks gives the compiler more freedom to reorder instructions.
    asm!(
        "rep movsb",
        inout("ecx") pre_byte_count => _,
        inout("rdi") dest => dest,
        inout("rsi") src => src,
        options(nostack, preserves_flags)
    );
    asm!(
        "rep movsq",
        inout("rcx") qword_count => _,
        inout("rdi") dest => dest,
        inout("rsi") src => src,
        options(nostack, preserves_flags)
    );
    asm!(
        "rep movsb",
        inout("ecx") byte_count => _,
        inout("rdi") dest => _,
        inout("rsi") src => _,
        options(nostack, preserves_flags)
    );
    dest
}

/// Determine optimal parameters for a `rep` instruction.
fn rep_param(dest: *mut c_void, mut count: usize) -> (usize, usize, usize) {
    // Unaligned writes are still slow on modern processors, so align the destination address.
    let pre_byte_count = ((8 - (dest as usize & 0b111)) & 0b111).min(count);
    count -= pre_byte_count;
    let qword_count = count >> 3;
    let byte_count = count & 0b111;
    (pre_byte_count, qword_count, byte_count)
}
