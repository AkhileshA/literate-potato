# Unit 01 — Basics

**Examples:** `basics_hello`, `basics_ownership`

Start here. After this unit you can write small programs using variables, control
flow, structs, enums, and `Option`, and you understand Rust's *ownership* model.

## Lessons

### L1. Hello world, variables & ownership
Run: `cargo run --bin basics_hello`

- `fn main()` — the program entry point.
- `let` binds an *immutable* value; `let mut` makes it changeable.
- **Shadowing**: a new `let` re-using the same name.
- Primitive types: integers, floats, booleans, `char`, `&str`, tuples.
- **Ownership**: a `String` owns its heap buffer; assigning it *moves* the
  buffer (the old binding dies). Copy types (integers etc.) just copy.

### L2. Functions, control flow, structs & enums
Run: `cargo run --bin basics_ownership`

- Functions: the last expression is the return value (no `return`, no `;`).
- `if`/`for`/`while`/`loop` — note `if` is an *expression*.
- `struct` groups named fields; `enum` models one-of choices (can carry data).
- `match` is exhaustive pattern matching. `Option<T>` = safe no-null.

## Practice

1. Write a function `fizzbuzz(n)` returning a `String`.
2. Make an enum `Operation { Add, Mul }` and a `match` that returns the right
   result for two integers.
3. Create a struct `Rectangle { w, h }` and a method `area()`.