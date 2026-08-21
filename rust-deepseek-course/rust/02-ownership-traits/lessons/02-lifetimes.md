# L2 — Lifetimes

**Example:** `cargo run --bin lifetimes`

Lifetimes are how Rust proves that **references never outlive the data they
borrow**. You already use them — every `&str` has one — but the compiler
usually figures them out for you (this is called *elision*). This lesson
makes the invisible explicit.

---

## 1. The problem

```rust
fn main() {
    let r;                       // r is declared...
    {
        let x = String::from("hi");
        r = &x;                  // ...but borrows x, which dies here!
    }
    println!("{r}");             // use-after-free in C, error in Rust
}
```

The compiler rejects this: `x` does not live long enough. Rust needs a way to
*talk about* how long a borrow is valid — that's a **lifetime parameter**,
written `'a`.

## 2. Structs that borrow

A struct holding a reference must say so, and must not outlive the borrow:

```rust
struct Title<'a> {
    text: &'a str,
}
```

Read `Title<'a>` as: "a Title borrowing text that lives for lifetime `'a`".
The compiler now guarantees `title` cannot outlive the `&str` it holds.

```rust
let long_lived = String::from("The quick brown fox");

{
    let title = Title { text: &long_lived }; // short borrow of a long-lived String
    println!("{}", title.text);
} // title and its borrow end here

println!("{long_lived}"); // still fine — the borrow ended above
```

If you tried `Title { text: &local_string }` where `local_string` dies first,
you get the "does not live long enough" error. This is a *good* error: it
catches dangling pointers at compile time.

## 3. Returning borrowed data

The tricky case is returning a reference. Which input does it borrow?

```rust
impl<'a> Title<'a> {
    // Returns the same lifetime as the stored text.
    fn first_word(&self) -> &'a str {
        self.text.split(' ').next().unwrap_or("")
    }
}
```

Here the returned `&str` borrows the *stored* `&'a str`, so it gets `'a`.
If we wrote `fn first_word(&self) -> &str`, the compiler would try to tie the
output to `&self`'s borrow — that would be too short and it would complain
about `'a` not being constrained.

## 4. Elision: when you don't write lifetimes

Most of the time you never write `'a`:

```rust
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}
```

This compiles thanks to the **elision rule**: a function with exactly one
input reference returns a reference tied to that input. Rust applies a few
such rules automatically; you only write lifetimes explicitly when:

- a struct stores a reference (must always declare), or
- a function takes *multiple* references and the output could borrow any of
  them, or
- the output borrows `self` vs. a field with a longer life.

**Practical advice:** let the compiler tell you. Write the code without
lifetimes; when the error says "missing lifetime specifier", add the
annotations it suggests.

## 5. `Copy` types sidestep all of this

```rust
let x = 5;
let y = &x;  // a borrow, fine while x lives
let z = x;   // a COPY — no borrow at all
```

Integers are `Copy`, so `z = x` copies the value and no reference relationship
exists. That's why primitives never trigger lifetime errors.

## 6. Lifetime jargon you'll see in docs

- `'static` — lives for the entire program (string literals, `&'static str`).
- `&'a mut T` — a mutable borrow valid for `'a`.
- `fn f<'a>(x: &'a str) -> &'a str` — output tied to input.
- `impl<'a>` — lifetimes also apply to impl blocks and structs.

---

## Exercises

1. Explain (in one sentence) why `struct Foo<'a> { s: &'a str }` needs `'a`
   but `struct Bar { n: i32 }` does not.
2. Write a function `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`
   returning the longer string. Why can't the compiler elide this one?
3. Write `struct Holder<'a> { s: &'a str }` with a method `fn get(&self) -> &str`
   that compiles without explicit lifetimes in the method signature.

### Solutions

1. `Foo` holds a reference, so the struct's validity depends on the borrowed
   data's lifetime; `Bar` owns its `i32`, so it's independent.
2.
   ```rust
   fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
       if a.len() >= b.len() { a } else { b }
   }
   ```
   There are *two* input references — elision can't know which one the output
   borrows, so you must say both share `'a`.
3.
   ```rust
   struct Holder<'a> { s: &'a str }
   impl<'a> Holder<'a> {
       fn get(&self) -> &str { self.s } // elided to the struct's 'a
   }
   ```

## Checkpoint

- [ ] I can explain why references need lifetime guarantees
- [ ] I can write a struct that borrows a `&str` and use it safely
- [ ] I understand the one-input-reference elision rule
- [ ] I know when explicit `'a` is required (structs, multiple refs)
