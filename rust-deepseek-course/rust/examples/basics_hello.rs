//! Unit 01 — Lesson 1: hello world, variables, ownership basics.
//!
//! > Run: `cargo run --bin basics_hello`
//!
//! Sections:
//!   1. hello world with a function
//!   2. variables: `let`, `mut`, shadowing, types
//!   3. primitive types
//!   4. ownership: move vs copy, then drop

// `fn` declares a function. `main` is the entry point.
// The name `main` is special — the runtime calls it automatically.
fn main() {
    hello("Rust");
    variables();
    types();
    ownership();
}

fn hello(name: &str) {
    // `println!` is a *macro* (note the `!`). Text in {..} is interpolation.
    println!("Hello, {name}!"); // the inline `name` inside {} uses capture
}

fn variables() {
    // `let` binds a name to a value. Values are *immutable* by default.
    let answer = 42;
    // answer = 43; // <-- compile error: cannot assign twice to immutable variable

    // `mut` makes a binding mutable so you can change it.
    let mut count = 0;
    count += 1;
    count += 1;

    // Shadowing: a *new* binding reusing the name, closing over the old one.
    let label = "widget";
    let label = label.len(); // shadows the &str with a usize
    println!("count={count}, label_len={label}, answer={answer}");
}

fn types() {
    // Integers: u/un-signed, width 8..128. Default is i32.
    let signed: i32 = -5;
    let unsigned: u64 = 5;
    let float: f64 = 3.14;
    let boolv: bool = true;
    let ch: char = 'Å';

    // A *string slice* &str (borrowed, immortal reference to UTF-8 text).
    let text: &str = "borrowed text";

    // Tuples: heterogeneous groups. Zero `()` is the unit value.
    let pair: (i32, &str) = (1, "one");
    let (a, b) = pair; // destructuring
    println!("{signed} {unsigned} {float} {boolv} {ch} {text} -> {} {} {}", a, b, pair.0);
}

fn ownership() {
    // `String` owns its text on the heap. Ownership is *moved* on assignment.
    let s1 = String::from("move me");
    let s2 = s1; // s1's heap buffer moved into s2 — s1 is now *dead*
    // println!("{s1}"); // <-- compile error: borrow of moved value s1
    println!("moved ok: {s2}");

    // Copy types (integers, bools, floats, &str, &T) are *copy*ed, not moved.
    let n1 = 10;
    let n2 = n1; // a cheap copy — both remain valid
    println!("both alive: {n1} + {n2} = {}", n1 + n2);
}