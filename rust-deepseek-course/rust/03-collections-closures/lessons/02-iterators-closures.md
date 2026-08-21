# L2 — Iterators & closures

**Example:** `cargo run --bin iterators`

Iterators are **lazy, chainable transformations** over data — arguably Rust's
most productive idiom. Closures are the inline functions you pass to them.

---

## 1. Closures: inline functions that capture

```rust
let offset = 100;
let shifted: Vec<i32> = data.iter().map(|x| x + offset).collect();
```

`|x| x + offset` is a **closure**: an anonymous function. Two properties
make them special:

1. **Capture**: unlike a named `fn`, a closure can *capture* variables from
   its environment (`offset` here) — by reference, by mutable reference, or
   by value, depending on what the body does.
2. **Inference**: parameter and return types are usually inferred.

Capture mode matters:

- `|x| x + offset` — borrows `offset` (read-only).
- `move || println!("{name}")` — **moves** `name` into the closure. This is
  essential when a closure must outlive its scope (e.g. sent to a thread in
  Unit 04). Without `move`, the thread could outlive the captured variable.

## 2. Iterators: lazy pipelines

An iterator produces a sequence of values on demand. The two core steps:

- **Producers**: `data.iter()` (borrow), `data.iter_mut()` (mutate),
  `data.into_iter()` (consume/move), or ranges like `0..10`.
- **Consumers**: `.collect()`, `.sum()`, `.max()`, `.count()`, `.for_each()`
  — these *pull* values and produce a final result.

Everything between is an **adapter**: it returns a *new iterator* that
transforms on the fly. Adapters do nothing until a consumer pulls:

```rust
let doubled: Vec<i32> = data.iter().map(|x| x * 2).collect(); // compute happens here
```

Without `.collect()` (or similar), no computation occurs. This laziness means
adapters cost nothing unless you use the result.

### The essential adapters

```rust
let data = vec![1, 2, 3, 4, 5, 6];

data.iter().map(|x| x * 2)            // transform each element
data.iter().copied().filter(|x| x % 2 == 0) // keep only even (copied: &i32 -> i32)
data.iter().fold(1, |acc, x| acc * x) // accumulate with a seed (product)
["1", "oops", "3"].iter()
    .filter_map(|s| s.parse::<i32>().ok()) // filter + map in one pass
vec![vec![1, 2], vec![3, 4]].iter().flatten() // one level of nested Vecs -> flat
```

Notes:

- `.map(|x| ...)` — `x` is `&i32` after `.iter()`; `.copied()` dereferences
  to `i32` so you don't fight reference types in closures.
- `.filter(|x| ...)` takes a predicate returning `bool`.
- `.filter_map` returns `Option<T>` from the closure; `None` values are
  dropped. Perfect for parsing with `.ok()`.
- `.fold(seed, |acc, x| ...)` is the general reduce; `sum`, `max`, `min`,
  `count` are the common special cases.

### Reducing

```rust
let total: i32 = data.iter().sum();           // must annotate the type
let biggest = data.iter().max().copied().unwrap_or(-1);
```

`.sum()` needs a type annotation — the compiler can't infer which integer you
want. `.max()` returns `Option<&T>` (empty iterators have no max), hence
`.copied().unwrap_or(-1)`.

## 3. Reading chains aloud

```rust
["1", "oops", "3"]
    .iter()
    .filter_map(|s| s.parse::<i32>().ok())
    .collect()
```

Read as: *"for each string, try to parse it as i32; keep only the successes"*.
Building these pipelines is like writing SQL — state your transformations,
and let the library handle the iteration.

---

## Exercises

1. Pipeline: `[1,2,3,4] -> keep even -> multiply by 10 -> sum`.
2. `fn keep_big(v: &Vec<i32>) -> Vec<i32>` keeping values `> 10`, using
   `filter` and `copied`.
3. Word frequency with `fold`: `HashMap<String, usize>` from a `&str`.
4. (Stretch) `flat_map` the `Vec<Vec<i32>>` and `filter_map` parse failures in
   one chain.

### Solutions

1.
   ```rust
   let sum: i32 = [1, 2, 3, 4]
       .iter()
       .copied()
       .filter(|x| x % 2 == 0)
       .map(|x| x * 10)
       .sum(); // 60
   ```
2.
   ```rust
   fn keep_big(v: &Vec<i32>) -> Vec<i32> {
       v.iter().copied().filter(|x| *x > 10).collect()
   }
   ```
3.
   ```rust
   fn word_freq(text: &str) -> HashMap<String, usize> {
       text.split_whitespace().fold(HashMap::new(), |mut m, w| {
           *m.entry(w.to_string()).or_insert(0) += 1;
           m
       })
   }
   ```
4.
   ```rust
   let n: Vec<Vec<&str>> = vec![vec!["1", "x"], vec!["2", "3"]];
   let parsed: Vec<i32> = n.into_iter().flatten()
       .filter_map(|s| s.parse().ok())
       .collect(); // [1, 2, 3]
   ```

## Checkpoint

- [ ] I can write a closure that captures a variable by reference
- [ ] I know why `move` closures exist and when to use them
- [ ] I can build a `map`/`filter`/`fold` pipeline and explain when it runs
- [ ] I can use `filter_map` to skip failures while parsing
