# Unit 02 — Ownership, Traits & Generics

**Examples:** `traits_generics`, `lifetimes`

Now you learn the ideas that make Rust unique: **trait** (behaviour contracts),
**generic** (type-polymorphism), and **lifetime** (borrow analysis).

## Lessons

### L1. Traits & generics
Run: `cargo run --bin traits_generics`

- `trait Describe { fn describe(&self) -> String; }` — a *contract*.
- `impl Describe for Dog` — implement the contract for a type.
- Generic function `fn shout<T: Describe>(t: &T)` — one function, many types.
- `Box<dyn Describe>` — a *trait object* (dynamic dispatch) for mixed collections.
- `struct Pair<A, B>` — generic structs. `where` clauses add readable bounds.

What "dyn" vs "static dispatch" means and why it matters for performance is a
key insight — this distinction powers everything DataFusion does later.

### L2. Lifetimes
Run: `cargo run --bin lifetimes`

- A `struct Title<'a>` *borrows* a `&str`; it cannot outlive the string.
- Elision: Rust infers most lifetimes; explicit `'a` writes only when a returned
  reference must be tied to an *input* reference rather than `self`.
- Copy types sidestep borrowing entirely.

## Practice

1. `trait Area { fn area(&self) -> f64; }` implemented for `Rect` and `Circle`.
2. A generic `fn bigger<T: PartialOrd>(a: T, b: T) -> T` returning the max.
3. `struct Wrapper<'a> { s: &'a str }` plus a method returning a lifetime-tied `&str`.