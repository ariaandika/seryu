#![allow(unsafe_op_in_unsafe_fn)]
use core::arch::naked_asm;

use genos::env::Stack;
use genos::process;

use crate::alloc::GlobalAlloc;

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
    exit(crate::main().is_err() as i32);
}

fn exit(status: i32) -> ! {
    crate::exit();
    process::exit(status)
}

#[cfg(not(test))]
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    crate::log::print_panic(info);
    exit(101);
}

#[unsafe(no_mangle)]
fn rust_eh_personality() {}

// ===== global allocator =====

#[global_allocator]
static ALLOC: GlobalAlloc = GlobalAlloc::new_global();
