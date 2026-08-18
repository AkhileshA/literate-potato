//! Unit 02 — Lesson 1: traits & generics.
//!
//! > Run: `cargo run --bin traits_generics`
//!
//! A *trait* is Rust's way to say "anything that can do these things".
//! Generics let one function/method work across many types that satisfy a bound.

use std::fmt::Display;

// --- Defining & implementing a trait ------------------------------------
trait Describe {
    fn describe(&self) -> String;
}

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

// --- Generic function with a *trait bound* --------------------------------
// `T: Describe` means "any type T that implements Describe".
fn shout<T: Describe>(thing: &T) {
    println!("HEY, that's {}.", thing.describe());
}

fn main() {
    let dog = Dog { name: "Rex".into() };
    let cat = Cat { lives: 9 };

    // Static dispatch: the dog object is known, so the exact impl is used.
    shout(&dog);
    shout(&cat);

    // Returning a boxed trait object because orientation is dynamic.
    let animals: Vec<Box<dyn Describe>> = vec![
        Box::new(dog),
        Box::new(cat),
    ];
    for a in animals {
        println!("animal: {}", a.describe());
    }

    generic_helpers();
}

// --- Generics over multiple bounds, plus a generic struct -----------------
struct Pair<A, B> {
    first: A,
    second: B,
}

// `impl<A, B>` — implement for all A and B. `where` adds readable bounds.
impl<A: Display, B: Display> Pair<A, B> {
    fn print(&self) {
        println!("({}, {})", self.first, self.second);
    }
}

// A function generic a single type constrained by two traits.
fn print_twice<T>(v: &T)
where
    T: Display + Clone,
{
    println!("{v}");
    println!("{}", v.clone());
}

fn generic_helpers() {
    let p = Pair {
        first: 3,
        second: "three",
    };
    p.print();
    print_twice(&42_i32);
}