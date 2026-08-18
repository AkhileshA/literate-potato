# Rust Language Track

A from-scratch path through Rust, from your first `hello world` to unsafe
systems programming, concurrency, and macros. **No prior Rust required.**

## Units

| Unit | Topic | What you will learn | Examples |
|------|-------|---------------------|----------|
| [01-basics](01-basics) | Getting started | Syntax, variables, ownership basics, control flow | `basics_hello`, `basics_ownership` |
| [02-ownership-traits](02-ownership-traits) | The heart of Rust | Refined ownership/borrowing, structs, enums, traits, generics, lifetimes | `traits_generics`, `lifetimes` |
| [03-collections-closures](03-collections-closures) | Everyday Rust | Vectors, HashMap, closures, iterators, `Result`/`Option`, error handling | `collections`, `iterators`, `errors` |
| [04-concurrency-async](04-concurrency-async) | Doing things in parallel | Threads, channels, `Send`/`Sync`, `Arc`, `async`/`await`, Tokio | `threads`, `async_tokio` |
| [05-advanced](05-advanced) | Systems power tools | `Box`/`Rc`/`RefCell`, `unsafe`, FFI, macros, modules & crates | `macros`, `unsafe_ffi`, `modules` |

## Getting started

```bash
cd examples
cargo run --bin basics_hello
```

Run with `--release` for optimized, fast examples.

## Prerequisite knowledge

- Comfort opening a terminal and editing text files.
- Any prior programming language is helpful but **not required** — every concept
  is introduced from scratch inside the lessons.

## Suggested pacing

- Week 1: unit 01 + unit 02 (a few hours each night).
- Week 2: unit 03 (most of your daily Rust time is spent here).
- Week 3: unit 04 (concurrency) — then come back to advance unit 05 at your own pace.

The examples are ordered alphabetically per the `[[bin]]`/`[[example]]` lists in
the [examples/Cargo.toml](examples/Cargo.toml), which matches the lesson order.