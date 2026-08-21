# L3 — Error handling with `Result`

**Example:** `cargo run --bin errors`

Rust has no exceptions. Failures are **values**: a function that can fail
returns `Result<T, E>`, and callers handle it explicitly. This keeps every
failure path visible and auditable.

---

## 1. `Result<T, E>`: success or failure, as data

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- `Ok(value)` — it worked, here's the value.
- `Err(e)` — it failed, here's the error.

`Result` is ordinary data: you can return it, store it, match on it.

## 2. Handling errors: `match`, helpers, and `?`

### Explicit `match`

```rust
fn parse_age(line: &str) -> Result<i32, String> {
    let (_, age_str) = line
        .split_once(':')                    // Option<(&str, &str)>
        .ok_or_else(|| format!("missing ':' in {line:?}"))?;  // Option -> Result

    let age: i32 = age_str
        .trim()
        .parse()                            // Result<i32, ParseIntError>
        .map_err(|e| e.to_string())?;       // enrich: ParseIntError -> String

    Ok(age)
}
```

Breaking down the two conversion helpers:

- **`ok_or_else(|| ...)`** — turns `Option` into `Result`: `Some(v)` → `Ok(v)`,
  `None` → `Err(lazy error)`. (Prefer `ok_or_else` over `ok_or` so the error
  is only built when needed.)
- **`.map_err(|e| e.to_string())`** — *enriches* the error: the underlying
  `ParseIntError` becomes our human-readable `String` type.

### The `?` operator

`?` is the workhorse:

- On `Ok(v)` → unwraps to `v` and continues.
- On `Err(e)` → **returns `Err(e)` from the enclosing function immediately**
  (after converting to the function's error type via `From`, if needed).

This is why `?` only works inside a function that returns `Result` (or
`Option`). `main` returns `()`, so you can't use `?` directly in `main` —
you either `match`, use `let-else`, or give `main` a `Result` return type.

### `let-else` for early exits

```rust
let Ok(age) = parse_age("bob: 25") else {
    println!("bob line is bad!");
    return;  // early exit — must diverge (return/break/panic)
};
println!("bob is {age}");
```

Read as: *"unpack `Ok`; if it's `Err`, run the else block and leave"*. Great
for validating inputs near the top of a function.

### Caller-side handling

```rust
match parse_age("alice: 30") {
    Ok(age) => println!("alice is {age}"),
    Err(e) => println!("invalid: {e}"),
}
```

You can also go `.unwrap()` / `.expect("msg")` — but those *panic* on `Err`.
They're fine in tests and prototypes; in real code prefer handling or `?`.

## 3. Propagating through real I/O

```rust
fn read_first_age(path: &str) -> Result<i32, String> {
    use std::fs;
    let contents = fs::read_to_string(path).map_err(|e| e.to_string())?;
    parse_age(contents.lines().next().unwrap_or(""))
}
```

`fs::read_to_string` returns `Result<String, io::Error>`. `?` propagates
`io::Error`, and `parse_age`'s `?` propagates `String`. With `From`
conversions you can mix error types — here we map everything to `String` for
simplicity (production code often uses a library like `thiserror` or
`anyhow`).

Note `fs_err_example` returns `Result<(), String>` — `Ok(())` signals
"success, no value". That's the standard "side-effect function" signature.

## 4. Why explicit errors?

- **No hidden control flow** — you can't forget a `try/catch`; callers see
  the failure type at compile time.
- **Failure is typed** — `Result<T, ParseIntError>` tells you *what* fails.
- **Auditable** — every error path is visible in the code; nothing
  unwinds behind your back.

---

## Exercises

1. `fn parse_pair(s: &str) -> Result<(String, i32), String>` for `"k:v"`
   using `split_once` + `?`.
2. `fn first_line(path: &str) -> Result<String, String>` reading a file and
   returning its first line — with `?` all the way.
3. Rewrite `parse_age`'s consumer in `main` using `let-else` twice (once for
   a valid and once for an invalid line — note which path panics).

### Solutions

1.
   ```rust
   fn parse_pair(s: &str) -> Result<(String, i32), String> {
       let (k, v) = s.split_once(':').ok_or_else(|| "missing ':'".to_string())?;
       let n: i32 = v
           .trim()
           .parse()
           .map_err(|e: std::num::ParseIntError| e.to_string())?;
       Ok((k.to_string(), n))
   }
   ```
2.
   ```rust
   fn first_line(path: &str) -> Result<String, String> {
       let contents = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
       Ok(contents.lines().next().unwrap_or("").to_string())
   }
   ```
3.
   ```rust
   let Ok((k, v)) = parse_pair("a: 1") else { return; };
   println!("{k} = {v}");
   // let-else with a bad line exits early — no panic
   let Ok(_) = parse_pair("nope") else { println!("expected failure"); return; };
   ```

## Checkpoint

- [ ] I can write a function returning `Result<T, E>` with `?`
- [ ] I can convert `Option` to `Result` with `ok_or_else`
- [ ] I can enrich errors with `map_err`
- [ ] I can handle errors in `main` with `match` and `let-else`
