# L1 — Hello world, variables & ownership

**Example:** `cargo run --bin basics_hello`

Welcome! This first lesson gets a program running and introduces the two ideas
everything else builds on: how bindings work, and Rust's **ownership** model.

---

## 1. Your first program

Every Rust program starts at `fn main()`. The runtime calls it automatically.

```rust
fn main() {
    hello("Rust");
    variables();
    types();
    ownership();
}
```

`fn` declares a function. Inside it, `println!` prints text:

```rust
fn hello(name: &str) {
    println!("Hello, {name}!"); // {name} interpolates the variable
}
```

- The `!` in `println!` means it is a **macro**, not a plain function (macros
  are covered in Unit 05 — for now, just use it).
- `{name}` is *inline capture*: Rust replaces it with the value of `name`.
  You can also write positional forms like `println!("{}", name)`.

To run the whole thing:

```bash
cd examples
cargo run --bin basics_hello
```

`cargo` builds and runs. `--bin basics_hello` picks this specific program from
the `examples/Cargo.toml` bin list.

## 2. Variables: `let`, `mut`, shadowing

```rust
let answer = 42;        // immutable by default
let mut count = 0;      // `mut` allows changing
count += 1;
```

Rules to internalize:

- **Immutability is the default.** `let x = 5; x = 6;` is a compile error.
  This is a feature: values that can't change are safe to share.
- **`let mut`** makes the binding writable.
- **Shadowing** lets a new `let` reuse a name, "covering" the old binding:

```rust
let label = "widget";
let label = label.len(); // now label is a usize, the old &str is gone
```

Shadowing is *not* mutation — it creates a fresh binding. That's why you can
shadow an immutable variable.

## 3. Primitive types

```rust
let signed: i32 = -5;        // signed integer, 32-bit (the default int)
let unsigned: u64 = 5;       // unsigned, 64-bit
let float: f64 = 3.14;       // double-precision float (default float)
let boolv: bool = true;
let ch: char = 'Å';          // a Unicode scalar value, 4 bytes
let text: &str = "borrowed text"; // a borrowed string slice
let pair: (i32, &str) = (1, "one"); // tuple: heterogeneous group
```

- Integer types are `i8..i128` and `u8..u128` (also `isize`/`usize`, which
  match pointer size — `usize` is what indexing uses).
- If you leave the type off, Rust infers: integers default to `i32`, floats to
  `f64`.
- Tuples group values of different types. You can *destructure* them:

```rust
let (a, b) = pair; // a = 1, b = "one"
```

- `()` is the "unit" — an empty tuple, the type of expressions that return
  nothing. Functions that return no value return `()`.

## 4. Ownership: the idea that makes Rust safe

Rust has no garbage collector. Instead, every value has a single **owner**,
and when the owner goes out of scope the value is **dropped** (freed)
immediately.

### Move semantics

A `String` owns its text buffer on the heap. Assigning it does **not** copy
the heap data — it *moves* ownership to the new binding:

```rust
let s1 = String::from("move me");
let s2 = s1;            // ownership of the buffer MOVES to s2
// println!("{s1}");    // <-- compile error: borrow of moved value
```

Why? Copying the heap buffer would be expensive; copying just a pointer would
lead to *two* owners freeing the same memory (a double-free bug). Rust's rule:
**a value has exactly one owner at a time.**

### Copy types

Some types are so cheap to copy that copying is free — these implement the
`Copy` trait: integers, floats, booleans, `char`, `&str`, `&T`, tuples of
`Copy` types.

```rust
let n1 = 10;
let n2 = n1;            // a copy, not a move — both stay valid
println!("{n1} + {n2}"); // OK
```

The mental model: if you see `String`, `Vec`, structs, etc., assignment
**moves**. If you see a primitive or a reference, assignment **copies**.

---

## Exercises

1. Add a function `double(x: i32) -> i32` and call it from `main` with
   shadowing (`let x = 5; let x = double(x);`).
2. Predict which of these compile, then test them:
   ```rust
   let a = String::from("x"); let b = a; println!("{a}");
   let c = 3.5; let d = c; println!("{c} {d}");
   ```
3. Create a tuple `(String, i32)` and destructure it. Note which part *moves*.

### Solutions

1.
   ```rust
   fn double(x: i32) -> i32 { x * 2 }
   // main:
   let x = 5;
   let x = double(x); // 10
   ```
2. The first does **not** compile (`a` was moved into `b`). The second is fine —
   `f64` is `Copy`.
3. `let (name, n) = (String::from("rust"), 1);` — `name` is moved (String),
   `n` is copied.

## Checkpoint

- [ ] I can run an example with `cargo run --bin <name>`
- [ ] I know the difference between `let` and `let mut` and shadowing
- [ ] I can name five primitive types
- [ ] I can explain *why* `let s2 = s1;` kills `s1` for `String` but not `i32`
