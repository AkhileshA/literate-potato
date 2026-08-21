# L2 — `unsafe` & FFI

**Example:** `cargo run --bin unsafe_ffi`

Rust gives you safe memory management **by default** — but sometimes you must
talk to C libraries or touch raw memory. `unsafe` is the escape hatch, and
with it you take on the compiler's safety guarantees yourself.

---

## 1. When you need `unsafe`

The compiler normally checks everything for you. Inside an `unsafe` block
you can do five things that are checked by *you* instead:

1. **Dereference a raw pointer** (`*ptr`).
2. Call a function declared in an `extern` block (FFI).
3. Access or modify a mutable static variable.
4. Implement an `unsafe` trait.
5. Read/write a union field.

Notice what `unsafe` does **not** do: it doesn't disable the borrow checker,
and it doesn't make your program faster by itself. It just widens what you're
allowed to write, under a promise: *you* uphold memory safety.

## 2. FFI: calling C code

Every Rust program links `libc`. You can declare C functions and call them:

```rust
use std::os::raw::c_int;

extern "C" {
    fn abs(j: c_int) -> c_int;   // C's abs from libc
}

fn main() {
    let v = -42;
    let av = unsafe { abs(v) };  // foreign calls must be inside unsafe
    println!("abs of {v} is {av}");
}
```

- `extern "C"` declares a foreign function using the C ABI (so the linker can
  find it).
- C types map to Rust types: `int` → `c_int`, `char*` → `*const c_char`, etc.
- The call is `unsafe` because the compiler can't verify the C library's
  behaviour.

## 3. Raw pointers

Raw pointers (`*const T`, `*mut T`) are the C-style pointers Rust lets you
dereference manually. No ownership, no lifetimes, no bounds — just an
address:

```rust
let x = 7;
let xp: *const i32 = &x;      // a raw pointer (implicit coercion)
let deref = unsafe { *xp };   // WE promise xp points at a valid i32
println!("{deref}");
```

And into owned buffers:

```rust
let mut buf = vec![1u8, 2, 3, 4];
let p = buf.as_mut_ptr();      // *mut u8 to the Vec's heap buffer
unsafe {
    *p.add(2) = 99;            // promise p+2 is in-bounds and aligned
}
println!("{buf:?}");           // [1, 2, 99, 4]
```

The obligations are yours: **in-bounds, aligned, non-null, live data,
unique/aliased per the rules**. Violate any and you get undefined behaviour —
the kind of bug that passes tests and crashes in production.

## 4. The safe-wrapper pattern

The idiomatic way to use `unsafe` is to **contain it**: a safe public
function with the unsafe internals behind it, so callers never see raw
pointers:

```rust
fn raw_to_val(ptr: *const i32) -> Option<i32> {
    if ptr.is_null() {
        None
    } else {
        Some(unsafe { *ptr }) // contained, checked by this function
    }
}
```

This is exactly how the standard library is built: `Vec`, `String`, `HashMap`
are unsafe internally, safe externally. The unsafe surface stays small and
auditable.

## 5. Rules of thumb

- **Only use `unsafe` where the borrow checker can't help** — FFI, raw
  memory layouts, performance-critical hot paths with provable invariants.
- Keep it **minimal and contained**: one small block per spot, behind a safe
  wrapper with a comment explaining the invariants.
- Prefer safe abstractions. `Vec`, `slice::get_unchecked`, `std::ffi`
  wrappers, and crates like `libc`/`nix` cover 99% of needs.
- **Never** write `unsafe` to silence a borrow-checker complaint.

---

## Exercises

1. Wrap C `abs` behind a safe `fn safe_abs(n: i32) -> i32` (with a unit test).
2. Using raw pointers, sum the elements of a `Vec<i32>` without iterators
   (hint: `as_ptr`, `add`, `read`).
3. (Stretch) Write a safe `fn first(buf: &[u8]) -> Option<u8>` using
   `get_unchecked` only after checking length.

### Solutions

1.
   ```rust
   fn safe_abs(n: i32) -> i32 {
       unsafe { abs(n) }   // C abs is defined for all i32
   }
   #[cfg(test)]
   mod tests {
       use super::*;
       #[test]
       fn abs_works() { assert_eq!(safe_abs(-5), 5); }
   }
   ```
2.
   ```rust
   let v = vec![1, 2, 3, 4];
   let p = v.as_ptr();
   let mut sum = 0;
   for i in 0..v.len() {
       sum += unsafe { *p.add(i) }; // bounds proven by v.len()
   }
   ```
3.
   ```rust
   fn first(buf: &[u8]) -> Option<u8> {
       if buf.is_empty() {
           None
       } else {
           // length checked above — safe to bypass bounds check
           Some(unsafe { *buf.get_unchecked(0) })
       }
   }
   ```

## Checkpoint

- [ ] I can name the five things `unsafe` unlocks
- [ ] I can declare and call an `extern "C"` function
- [ ] I can dereference a raw pointer with a stated invariant
- [ ] I can wrap unsafe code behind a safe API
