//! Unit 05 — Lesson 3: modules & visibility.
//!
//! > Run: `cargo run --bin modules`
//!
//! Organize code into modules. Here both submodules are inline; in real
//! projects each would often be its own file, e.g. `math.rs`.

mod math {
    // `pub` exposes this to the parent and beyond.
    pub fn add(a: i32, b: i32) -> i32 {
        // helper is private to `math`
        a + b
    }

    pub fn double(n: i32) -> i32 {
        // Uses the private helper `helper`.
        helper(n) * 2
    }

    fn helper(n: i32) -> i32 {
        n
    }
}

mod greetings {
    pub fn hello(name: &str) {
        println!("hi, {name}!");
    }
    // No `pub` → private: only visible inside `greetings`.
    fn goodbye() {
        println!("bye!");
    }
}

fn main() {
    // Fully-qualified path to an item in a module.
    let total = math::add(2, 3);
    println!("add(2,3)={total}, double={}", math::double(total));

    // `use` brings a path into scope for convenience.
    use math::{add, double};
    println!("add={}, double={}", add(9, 1), double(5));

    greetings::hello("there");
    // greetings::goodbye(); // <-- compile error: `goodbye` is private
}