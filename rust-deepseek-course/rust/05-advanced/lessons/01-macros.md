# L1 — Declarative macros (`macro_rules!`)

**Example:** `cargo run --bin macros`

Macros are **code that writes code**, expanded at compile time. `macro_rules!`
is Rust's declarative macro system: you write a *pattern* and a *template*,
and the compiler matches tokens and expands them — before type checking.

---

## 1. Anatomy of a `macro_rules!` macro

```rust
macro_rules! shout {
    ($msg:expr) => {
        println!("{}!!", stringify!($msg))
    };
}
```

- `macro_rules! shout` — defines a macro named `shout`.
- `($msg:expr)` — the **matcher**: "one expression, bound to `$msg`".
  Fragment types include `expr` (expression), `ident` (identifier), `ty`
  (type), `pat`, `tt`, and more.
- `=> { ... }` — the **transcription**: what the macro expands to.
- `$msg` inside the body is substituted with the actual tokens passed in.

Use it:

```rust
shout!(42);
// expands to: println!("{}!!", stringify!(42));
```

`stringify!(...)` converts the *tokens* of an expression into a string
literal — it never evaluates the expression. That's how `shout!(1+2)` prints
"1+2" rather than "3".

## 2. Repetition: `$( ... ),*`

The `vec!` macro works for *any* number of elements. You can write the same
with repetition:

```rust
macro_rules! sum {
    ($($x:expr),* $(,)?) => {
        {
            let mut total = 0;
            $( total += $x; )*   // repeat this for each matched $x
            total
        }
    };
}
```

- `$($x:expr),*` — "zero or more expressions separated by commas", each
  bound to `$x`.
- `$(,)?` — an optional trailing comma (Rust 2018+ allows `sum!(1, 2,)`).
- `$( total += $x; )*` — the body repeats once per match, so `sum!(1, 2, 3)`
  expands to three `total += ...` statements.

```rust
let s1 = sum!(1, 2, 3);        // 6
let s2 = sum!(1, 2, 3, 4, 5);  // 15
```

`sum!` works because `$x:expr` is *any* expression — you couldn't write that
with a plain function (well, you could with generics + arrays, but
expressions are more flexible).

## 3. When to use macros vs functions

**Prefer functions and generics.** They're type-checked, callable, and
composable. Reach for `macro_rules!` when:

- you need **variadic** syntax (`vec![1,2,3]` — any length),
- you want to work with *tokens* rather than values (`stringify!`),
- you're generating items (structs, impls) rather than expressions,
- you need to write code you can't express as a function call (like
  `println!`'s format-string magic).

Things like `println!`, `vec!`, `matches!`, and `assert_eq!` are macros —
familiar tools, implemented with the same mechanism.

## 4. Hygiene & gotchas

- Macros are **hygienic** for local variables — `sum!`'s `total` won't clash
  with a caller's `total`.
- A macro's body must produce valid Rust after expansion; errors surface at
  *expansion time* and can be cryptic.
- Testing macros is easy: use them inside `#[test]` functions like any code.

---

## Exercises

1. Write `vec2![1, 2, 3]` producing a `Vec<i32>` — copy `vec!`'s behavior
   with repetition.
2. Write `max2!(a, b)` returning the larger of two expressions.
3. (Stretch) Write a macro `double_let!(x = 5)` that expands to
   `let x = 5; let x = x * 2;`.

### Solutions

1.
   ```rust
   macro_rules! vec2 {
       ($($x:expr),* $(,)?) => {{
           let mut v = Vec::new();
           $(v.push($x);)*
           v
       }};
   }
   ```
2.
   ```rust
   macro_rules! max2 {
       ($a:expr, $b:expr) => {{
           let a = $a;
           let b = $b;
           if a > b { a } else { b }
       }};
   }
   ```
   (The `let` bindings avoid evaluating `$a`/`$b` twice.)
3.
   ```rust
   macro_rules! double_let {
       ($name:ident = $val:expr) => {
           let $name = $val;
           let $name = $name * 2;
       };
   }
   // A macro expanding to `let` statements must be invoked as a *statement*
   // (a `;` at the call site), not inside an expression:
   double_let!(y = 5);
   ```

## Checkpoint

- [ ] I can explain what `macro_rules!` does at compile time
- [ ] I can write a matcher with `$x:expr` and repetition
- [ ] I know when a macro is the right tool vs a function
- [ ] I can use `stringify!` meaningfully
