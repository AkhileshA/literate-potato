# L1 — Traits & generics

**Example:** `cargo run --bin traits_generics`

This lesson covers the two mechanisms that make Rust code reusable without
sacrificing performance: **traits** (behaviour contracts) and **generics**
(code that works over many types).

---

## 1. Traits: behaviour contracts

A trait says "anything that implements me can do these things":

```rust
trait Describe {
    fn describe(&self) -> String;
}
```

Types declare they support the contract with `impl ... for ...`:

```rust
struct Dog { name: String }
struct Cat { lives: u8 }

impl Describe for Dog {
    fn describe(&self) -> String {
        format!("a dog named {}", self.name)
    }
}

impl Describe for Cat {
    fn describe(&self) -> String {
        format!("a cat with {} lives", self.lives)
    }
}
```

Now `dog.describe()` and `cat.describe()` both work, even though `Dog` and
`Cat` share no other relationship. Traits can also provide **default method
bodies** that implementations may override.

## 2. Generic functions: one function, many types

Combine a generic type parameter with a **trait bound**:

```rust
fn shout<T: Describe>(thing: &T) {
    println!("HEY, that's {}.", thing.describe());
}

shout(&dog); // works
shout(&cat); // works
```

Read `fn shout<T: Describe>` as "for any type `T` that implements
`Describe`". The compiler *knows* `T` can only be types that have
`describe`, so the body type-checks.

### Static vs dynamic dispatch (important!)

When you write `shout(&dog)`, the compiler knows the exact type, so it can
**inline/monomorphize**: it emits a specialized `shout::<Dog>`. This is
*static dispatch* — no runtime lookup, maximum speed.

Sometimes the type is only known at runtime (e.g. a mixed collection). Then
you need a **trait object** — `Box<dyn Describe>`:

```rust
let animals: Vec<Box<dyn Describe>> = vec![
    Box::new(dog),
    Box::new(cat),
];
for a in animals {
    println!("animal: {}", a.describe());
}
```

`dyn Describe` means "some type implementing Describe, decided at runtime".
Calls go through a *vtable* (dynamic dispatch) — a tiny pointer chase per
call. The rule of thumb: **generics when the type is known (fast, most
common), trait objects when you need heterogeneous collections or runtime
polymorphism.**

## 3. Generic structs & where clauses

```rust
struct Pair<A, B> {
    first: A,
    second: B,
}

impl<A: Display, B: Display> Pair<A, B> {
    fn print(&self) {
        println!("({}, {})", self.first, self.second);
    }
}
```

- `Pair<A, B>` is a struct over two types. `Pair { first: 3, second: "three" }`
  becomes `Pair<i32, &str>` automatically.
- `impl<A: Display, B: Display>` implements the block for **every** pair of
  types that both implement `Display`.

For more than one bound, use the readable `where` form:

```rust
fn print_twice<T>(v: &T)
where
    T: Display + Clone,
{
    println!("{v}");
    println!("{}", v.clone());
}
```

`T: Display + Clone` means "implements both Display and Clone". Multiple
generic parameters and long bound lists are where `where` shines.

## 4. Standard library traits you'll meet constantly

- `Display` / `Debug` — formatting (`{}` vs `{:?}`; derive `Debug`).
- `Clone` / `Copy` — owned copies; `Copy` is `Clone` for cheap types.
- `PartialOrd` / `Ord` — comparison (`<`, `>`).
- `Iterator` / `IntoIterator` — the whole Unit 03 pipeline.
- `From` / `TryFrom` — conversions, used by `?` in error handling.

These are ordinary traits; reading their docs builds vocabulary fast.

---

## Exercises

1. `trait Area { fn area(&self) -> f64; }` implemented for `Rect` and
   `Circle` (you choose the shapes).
2. `fn bigger<T: PartialOrd>(a: T, b: T) -> T` returning the max.
3. `struct Wrapper<'a> { s: &'a str }` with a `Display` impl.
4. (Stretch) Rewrite exercise 1's `area` to take a `Box<dyn Area>` list and
   sum all areas — notice the dynamic dispatch.

### Solutions

1.
   ```rust
   trait Area { fn area(&self) -> f64; }
   struct Rect { w: f64, h: f64 }
   struct Circle { r: f64 }
   impl Area for Rect { fn area(&self) -> f64 { self.w * self.h } }
   impl Area for Circle { fn area(&self) -> f64 { std::f64::consts::PI * self.r * self.r } }
   ```
2.
   ```rust
   fn bigger<T: PartialOrd>(a: T, b: T) -> T {
       if a > b { a } else { b }
   }
   ```
   (This needs `a > b`, which `PartialOrd` provides.)
3.
   ```rust
   struct Wrapper<'a> { s: &'a str }
   impl std::fmt::Display for Wrapper<'_> {
       fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
           write!(f, "[{}]", self.s)
       }
   }
   ```

## Checkpoint

- [ ] I can define a trait and implement it for two different types
- [ ] I can write a generic function with one and with multiple bounds
- [ ] I can explain static vs dynamic dispatch and when each applies
- [ ] I can use `Box<dyn Trait>` for a mixed-type collection
