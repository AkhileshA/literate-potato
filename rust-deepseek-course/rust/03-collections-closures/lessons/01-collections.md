# L1 — Collections

**Example:** `cargo run --bin collections`

`Vec`, `String`, and `HashMap` cover most everyday data munging in Rust.
This lesson builds fluency with the three you'll reach for every day.

---

## 1. `Vec<T>`: growable, contiguous, owned

```rust
let mut v: Vec<i32> = vec![];   // empty, with type hint
v.push(1);
v.push(2);

let v2 = vec![10, 20, 30];      // the vec! macro is the normal way
```

### Reading: indexing vs `.get`

```rust
let first = v[0];     // panics if out of range — use when you KNOW it's there
let maybe = v.get(10); // Option<&i32> — None instead of a crash
```

Indexing is convenient but panics; `.get` returns an `Option` you can handle.
Reach for `.get` whenever the index comes from user input or parsing.

### Iterating: borrowed or mutable

```rust
for x in v.iter() {       // yields &i32 — read-only
    let _ = x;
}
for x in &mut v2 {        // sugar for v2.iter_mut() — yields &mut i32
    *x *= 2;
}
```

- `v.iter()` borrows the elements.
- `&v2` in a `for` is the idiomatic shorthand for read iteration.
- `&mut v2` lets you *edit in place* — `*x *= 2` writes through the reference.
- `v.into_iter()` consumes the vector (moves it) — see Lesson 2.

## 2. `String` vs `&str`

- `&str` — a **borrowed view** of UTF-8 text (immutable).
- `String` — an **owned, growable, mutable** UTF-8 buffer.

```rust
let mut s = String::from("hello");
s.push(' ');
s.push_str("world");

let n = 3;
s.push_str(&format!("it's {} degrees", n)); // format! builds a String
```

Rule of thumb: **`&str` for parameters and read-only use, `String` for
ownership and building.**

### UTF-8 is real

Strings are bytes of UTF-8. Iterating:

```rust
let mut count = 0;
for c in s.chars() {   // chars() decodes Unicode, not bytes
    count += 1;
}
```

If `s` contains `'é'`, `s.len()` counts its *bytes* (2), while `.chars().count()`
counts one character. Indexing strings by byte position (`s[0]`) panics on
non-ASCII boundaries — use `.chars().nth(i)` or slicing at char boundaries.

## 3. `HashMap<K, V>`: key → value

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert("alice", 50);
scores.insert("bob", 60);
```

### The upsert idiom: `entry` + `or_insert`

```rust
scores.entry("alice").or_insert(0);   // alice exists -> keeps 50
scores.entry("carol").or_insert(10);  // new key -> inserts 10
```

`entry(key)` gives you a *vacancy* API: `or_insert(v)` inserts `v` only if the
key is absent and returns `&mut V` to the value either way. This is the
one-liner for "increment a counter":

```rust
*counts.entry(word).or_insert(0) += 1;
```

### Reading and iterating

```rust
if let Some(score) = scores.get("alice") {  // Option<&V>
    println!("alice scored {score}");
}
for (name, score) in &scores {              // (&K, &V) pairs
    println!("{name} -> {score}");
}
```

`get` returns `Option<&V>` — `if let` is the friendly way to unwrap it.
Iteration order is arbitrary (hash-based); sort keys first if you need order.

## 4. Split, collect, join

```rust
let s = "a,b,c,d";
let parts: Vec<&str> = s.split(',').collect();
let joined = parts.join("/");   // "a/b/c/d"
```

`.split(',')` returns an iterator; `.collect()` turns it into a `Vec` (or
anything else `FromIterator` — like `HashSet`). `.join()` recombines. This
split→transform→collect pattern is everywhere.

---

## Exercises

1. `fn word_count(text: &str) -> HashMap<String, usize>` — count each word's
   occurrences (hint: `split_whitespace`, `entry().or_insert(0)`).
2. Given `let mut v = vec![5, 1, 4, 2];` sort it, then print the largest via
   `.last()` (or `v.iter().max()`).
3. Build a `String` from a `Vec<char>` and print its length in *characters*.

### Solutions

1.
   ```rust
   use std::collections::HashMap;
   fn word_count(text: &str) -> HashMap<String, usize> {
       let mut counts = HashMap::new();
       for word in text.split_whitespace() {
           *counts.entry(word.to_string()).or_insert(0) += 1;
       }
       counts
   }
   ```
2.
   ```rust
   let mut v = vec![5, 1, 4, 2];
   v.sort();
   println!("{}", v.last().unwrap()); // 5
   ```
3.
   ```rust
   let cs = vec!['h', 'é', 'l', 'l', 'o'];
   let s: String = cs.into_iter().collect();
   println!("{} chars", s.chars().count()); // 5
   ```

## Checkpoint

- [ ] I can push to and read from a `Vec` safely (`get` vs indexing)
- [ ] I know when to use `String` vs `&str`
- [ ] I can use `entry().or_insert()` for counters/upserts
- [ ] I can split, transform, and join strings
