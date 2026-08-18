# Unit 05 — Advanced Systems Tools

**Examples:** `macros`, `unsafe_ffi`, `modules`

The power tools: metaprogramming, unsafe/FFI, module organization.

## Lessons

### L1. Declarative macros
Run: `cargo run --bin macros`

- `macro_rules!` matches token patterns and expands at compile time.
- `$msg:expr`, repetition with `$( ... ),*`, `stringify!`.
- When to use macros vs functions (macros for flexibility/variadic; but prefer
  functions/generics whenever possible).

### L2. `unsafe` & FFI
Run: `cargo run --bin unsafe_ffi`

- When `unsafe` is needed: raw-pointer deref, calling foreign code, some intrinsics.
- Declaring `extern "C"` functions (here calling C `abs`).
- Safe API wrapping unsafe internals, so callers never see raw pointers.
- **Rule of thumb**: only use `unsafe` where the borrow checker cannot help you; keep
  it minimal and behind safe wrappers.

### L3. Modules & crates
Run: `cargo run --bin modules`

- `mod` organizes code; `pub` controls visibility.
- `use` brings paths into scope.
- Cargo projects: a package with `src/lib.rs` (library) + `src/main.rs` (binary),
  optional members (workspaces).

## Practice

1. Write a `macro_rules!` `vec2![..]` that builds a `Vec` like `vec!`.
2. Wrap an `unsafe` FFI call (e.g. `abs`) behind a safe function with a unit test.
3. Split the `math` module into a separate `math.rs` file and include it.