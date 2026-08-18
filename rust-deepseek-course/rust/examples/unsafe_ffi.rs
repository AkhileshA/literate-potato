//! Unit 05 — Lesson 2: `unsafe` and FFI (C interop).
//!
//! > Run: `cargo run --bin unsafe_ffi`
//!
//! `unsafe` lets you dereference raw pointers and call foreign functions. The
//! compiler stops holding your hand — YOU must uphold safety invariants.

use std::os::raw::c_int;

// FFI: declare a C function we link against. `abs` lives in the C libc which
// every Rust program links by default.
extern "C" {
    fn abs(j: c_int) -> c_int;
}

fn main() {
    // 1) Call a foreign (C) function inside `unsafe`.
    let v = -42;
    let av = unsafe { abs(v) };
    println!("abs of {v} is {av}");

    // 2) Dereference a raw pointer.
    let x = 7;
    let xp: *const i32 = &x;          // a raw pointer, no automatic safety
    let deref = unsafe { *xp };       // we promise xp is valid
    println!("deref raw pointer: {deref}");

    // 3) Build a Vec and poke at its buffer via raw pointers.
    let mut buf = vec![1u8, 2, 3, 4];
    let p = buf.as_mut_ptr();
    unsafe {
        // Offset + write: we promise p+2 is in-bounds and aligned.
        *p.add(2) = 99;
    }
    println!("after raw write: {buf:?}");

    // NOTE: Using `unsafe` when it's avoidable is a code smell. Prefer safe
    // abstractions. The point here is to show that control exists when needed.
}

// Demonstrate an unsafe *safe-wrapper*: expose safety through a safe API.
fn raw_to_val(ptr: *const i32) -> Option<i32> {
    if ptr.is_null() {
        None
    } else {
        // Unsafe internals behind a safe function signature.
        Some(unsafe { *ptr })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_abs_negative() {
        let v = unsafe { abs(-5) };
        assert_eq!(v, 5);
    }
}