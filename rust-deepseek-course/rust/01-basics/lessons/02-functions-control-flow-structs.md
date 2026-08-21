# L2 — Functions, control flow, structs & enums

**Example:** `cargo run --bin basics_ownership`

Now we look at the building blocks you'll compose every program from:
functions, the three loop styles, and Rust's two data shapes: `struct` (this
*and* that) and `enum` (this *or* that).

---

## 1. Functions

```rust
fn rectangle_area(w: f64, h: f64) -> f64 {
    w * h // the last expression is the return value
}
```

Three things to notice:

- Parameters are typed: `w: f64, h: f64`.
- The return type comes after `->`.
- **The last expression is the return value.** No `return`, no semicolon.
  Add a `;` and the function returns `()` instead — a classic beginner bug.

```rust
fn area_with_print(w: f64, h: f64) -> f64 {
    println!("computing...");
    w * h   // expression: this is returned
}
```

`return` exists but is used for early exits only.

## 2. Control flow

### `if` is an expression

In most languages `if` is a statement. In Rust it produces a value:

```rust
let msg = if n > 5 {
    "big"
} else if n > 0 {
    "small positive"
} else {
    "zero or negative"
};
```

Every branch must be the same type (here all `&str`). The trailing `;` binds
the value into `msg`.

### Loops

```rust
// for: over ranges (.. excludes the end, ..= includes it)
let mut sum = 0;
for i in 0..=5 {      // 0,1,2,3,4,5
    sum += i;
}

// while: condition-based
let mut x = 3;
while x > 0 { x -= 1; }

// loop: infinite until `break`
let mut y = 0;
loop {
    y += 1;
    if y >= 3 { break; }
}
```

`for` also iterates collections (`for x in &vec`), which you'll see in Unit 03.
`break` and `continue` work as in other languages; `break` can also carry a
value out of a `loop`.

## 3. Structs: named fields

A `struct` groups related data:

```rust
struct Point {
    x: f64,
    y: f64,
}

let p = Point { x: 10.0, y: 20.0 };
println!("point = ({}, {})", p.x, p.y);
```

Fields are accessed with `.`. You'll add methods with `impl` in Unit 02 —
a struct is just the data shape.

## 4. Enums: one-of

An `enum` models alternatives — exactly one variant at a time. Variants can
carry data:

```rust
enum Direction {
    North,
    East,
    South(String),        // tuple variant: carries a String
    West { distance: u32 }, // struct variant: named fields
}
```

Constructing and matching:

```rust
let d = Direction::South("lower".to_string());
match d {
    Direction::North => println!("going North"),
    Direction::East => println!("going East"),
    Direction::South(tip) => println!("going South ({tip})"),
    Direction::West { distance } => println!("going West {distance}"),
}
```

Note `match` here is also an expression, and it is **exhaustive**: the compiler
forces you to handle every variant. That exhaustiveness is why refactoring an
enum can't silently break callers.

## 5. `Option<T>`: safe no-null

Rust has no `null`. Instead, "maybe a value" is spelled `Option<T>`:

```rust
let maybe: Option<i32> = Some(5);

let doubled = match maybe {
    Some(v) => v * 2,
    None => 0,
};

// Convenience methods:
let fallback = maybe.unwrap_or(100); // Some(v) -> v, None -> 100
// maybe.unwrap()                     // panic on None — use sparingly!
```

`Option` is an enum with two variants (`Some(T)` and `None`) — it's just
language you already know, applied to null-safety. Methods like `unwrap_or`,
`map`, and `ok_or` turn the `match` into one-liners; you'll see them daily.

---

## Exercises

1. `fizzbuzz(n: i32) -> String`: `"Fizz"` if divisible by 3, `"Buzz"` by 5,
   `"FizzBuzz"` by both, else the number itself.
2. `enum Operation { Add, Mul }` and a function `apply(op, a, b) -> i32`
   using `match`.
3. `struct Rectangle { w, h }` with an `impl` block providing `fn area(&self)`.

### Solutions

1.
   ```rust
   fn fizzbuzz(n: i32) -> String {
       match (n % 3, n % 5) {
           (0, 0) => "FizzBuzz".to_string(),
           (0, _) => "Fizz".to_string(),
           (_, 0) => "Buzz".to_string(),
           _ => n.to_string(),
       }
   }
   ```
2.
   ```rust
   enum Operation { Add, Mul }
   fn apply(op: Operation, a: i32, b: i32) -> i32 {
       match op {
           Operation::Add => a + b,
           Operation::Mul => a * b,
       }
   }
   ```
3.
   ```rust
   struct Rectangle { w: f64, h: f64 }
   impl Rectangle {
       fn area(&self) -> f64 { self.w * self.h }
   }
   ```
   (`&self` borrows the struct; methods are covered properly in Unit 02.)

## Checkpoint

- [ ] I can write a function whose last expression is the return value
- [ ] I know how `if` as an expression differs from other languages
- [ ] I can match exhaustively on an enum and explain why that's useful
- [ ] I can write code using `Option` without `unwrap` panic risk
