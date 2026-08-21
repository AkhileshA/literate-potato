# L3 — Modules & crates

**Example:** `cargo run --bin modules`

A Rust project grows fast. **Modules** organize code into namespaces;
**crates** are the distributable unit. This lesson covers both, plus how
Cargo wires them together.

---

## 1. Modules: namespaces & visibility

```rust
mod math {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn double(n: i32) -> i32 {
        helper(n) * 2  // calls the private helper below
    }

    fn helper(n: i32) -> i32 {
        n   // PRIVATE: only visible inside `math`
    }
}
```

Rules:

- `mod math { ... }` creates a module — a namespace with its own items.
- **Everything is private by default.** `pub` exposes items to the parent and
  beyond.
- Privacy is *per-module-tree*: a child module can see everything in its
  ancestors; siblings must be granted `pub`.
- This is the real-world version of what you saw with `fn helper` — the
  private function keeps `math`'s internals hidden.

Using it:

```rust
fn main() {
    // Fully-qualified path:
    let total = math::add(2, 3);

    // `use` brings paths into scope:
    use math::{add, double};
    println!("add={}, double={}", add(9, 1), double(5));

    // math::helper(1);  // <-- compile error: private
}
```

`use` is pure convenience — it doesn't move anything, it just shortens the
path. `crate::math::add` (from a child module) and `super::` (parent) are the
other path forms you'll see.

## 2. Module trees & files

Modules nest: `mod outer { mod inner { ... } }`. In larger projects each
module becomes a file:

```rust
// src/main.rs
mod math;                    // looks for src/math.rs (or src/math/mod.rs)
use math::add;

fn main() {
    println!("{}", add(2, 3));
}
```

```rust
// src/math.rs
pub fn add(a: i32, b: i32) -> i32 { a + b }
```

The compiler follows the tree: `mod math;` → `src/math.rs`;
`mod math { mod stats; }` → `src/math/stats.rs`.

## 3. Crates: libraries and binaries

A **crate** is the unit of compilation. A typical Cargo *package* has:

```
my-package/
├── Cargo.toml
└── src/
    ├── lib.rs      # the library crate (exports the API)
    └── main.rs     # the binary crate (uses the library)
```

- `src/lib.rs` — compiled as a **library crate**, consumable by others via
  `use my_package::...`.
- `src/main.rs` — the **binary crate**; it can `use my_package::...` to call
  the library. This "bin uses lib" split is the idiomatic structure for
  programs with a real API.
- This example project instead uses the `examples/` convention: one bin per
  file declared in `[[bin]]`, which is why `cargo run --bin basics_hello`
  works.

`pub` is what makes items part of a crate's *public API* — external users see
only what `lib.rs` re-exports. Your module's private functions stay private
even inside a published crate.

## 4. Workspaces & external crates

- **Dependencies**: `[dependencies]` in `Cargo.toml` (e.g. this course's
  `tokio = { version = "1", features = ["full"] }`). Cargo fetches, builds,
  and pins them via `Cargo.lock`.
- **Workspaces**: a root `Cargo.toml` with `[workspace] members = [...]`
  groups several packages sharing one lockfile and build cache — the standard
  layout for multi-crate projects.

---

## Exercises

1. Move the `math` module from this example into a separate `math.rs` file
   (in a scratch project) and `use` it from `main`.
2. Add a `pub(crate)` item and observe which scopes can see it.
3. (Stretch) Create a tiny package with `lib.rs` + `main.rs`, and call a
   `lib.rs` function from `main.rs` with a fully-qualified path.

### Solutions

1.
   ```rust
   // main.rs
   mod math;
   fn main() { println!("{}", math::add(2, 3)); }
   // math.rs
   pub fn add(a: i32, b: i32) -> i32 { a + b }
   ```
2.
   ```rust
   mod a { pub(crate) fn f() {} }  // visible anywhere in this crate, not outside
   fn main() { a::f(); }           // OK inside the crate
   ```
3.
   ```rust
   // lib.rs
   pub fn greet() -> &'static str { "hello" }
   // main.rs
   fn main() { println!("{}", my_package::greet()); }
   ```

## Checkpoint

- [ ] I can create modules and control visibility with `pub`
- [ ] I can split a module into its own file
- [ ] I understand library crates (`lib.rs`) vs binary crates (`main.rs`)
- [ ] I know what `[dependencies]`, `Cargo.lock`, and workspaces are for
