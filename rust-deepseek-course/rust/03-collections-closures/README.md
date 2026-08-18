# Unit 03 — Collections, Closures & Errors

**Examples:** `collections`, `iterators`, `errors`

This is the language you'll use daily: data containers, transformation pipelines,
and the `Result` type that keeps errors explicit.

## Lessons

### L1. Collections
Run: `cargo run --bin collections`

- `Vec<T>`: growable owned arrays — push, index, iterate, `.get` (safe `Option`).
- `String` vs `&str`: owned mutable UTF-8 vs borrowed view.
- `HashMap<K, V>`: key/value lookup with the `entry().or_insert()` idiom.
- `.split().collect()` and `.join()`.

### L2. Iterators & closures
Run: `cargo run --bin iterators`

- **Closures**: inline functions that can borrow/capture surroundings.
- **Iterator adapter chain**: `map`, `filter`, `fold`, `filter_map`, `flatten`.
- Laziness: nothing is computed until `.collect()` (or `.sum()` etc.).
- `move` closures for ownership transfer (used heavily with threads).

### L3. Errors
Run: `cargo run --bin errors`

- `Result<T, E>` = `Ok(T)` | `Err(E)`.
- The `?` operator: unwrap-on-success, *propagate* on failure.
- `ok_or`/`map_err` to enrich errors; `let-else` for early exits.
- Explicit error handling beats exceptions — this makes failures auditable.

## Practice

1. A `fn word_count(text: &str) -> HashMap<String, usize>`.
2. A pipeline: `[1,2,3,4] -> even -> *10 -> sum`.
3. `fn parse("k:v") -> Result<(String,i32), String>` using `?` and `split_once`.