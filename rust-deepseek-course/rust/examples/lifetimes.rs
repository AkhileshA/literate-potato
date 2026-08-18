//! Unit 02 — Lesson 2: lifetimes.
//!
//! > Run: `cargo run --bin lifetimes`
//!
//! Lifetimes are how Rust proves references never outlive the data they borrow.
//! Most of the time they're *elided* (inferred) — you add them only when one
//! input reference's lifetime must be tied to the return/output reference.

// A struct that *borrows* a &str must declare a lifetime parameter `'a`.
// The struct cannot outlive the string it points at.
struct Title<'a> {
    text: &'a str,
}

impl<'a> Title<'a> {
    // The budget returned &str takes the *same* lifetime 'a as the stored
    // &str, so it's legal. (If it borrowed `self` we'd need a separate,
    // shorter lifetime.)
    fn first_word(&self) -> &'a str {
        self.text.split(' ').next().unwrap_or("")
    }
}

// Elided lifetime rule in action: one input reference -> output borrows it.
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

fn main() {
    // `long_lived` lives for the whole main. `title` borrows it.
    let long_lived = String::from("The quick brown fox");

    {
        // Inside a narrower scope we *re-borrow* it for a short while.
        let title = Title { text: &long_lived };
        println!("title text: {}", title.text);
        println!("first_word: {}", title.first_word());
    } // title (and its borrow) ends here

    // borrowed reference is still usable after — borrow ended above.
    println!("long_lived: {long_lived}");

    // The free function with elided lifetimes works the same way.
    let w = first_word(&long_lived);
    println!("free first_word: {w}");

    demonstrate_copies();
}

// Demonstrates that Copy (e.g. integers) sidestep borrow concerns entirely.
fn demonstrate_copies() {
    let x = 5;
    let y = &x;              // & borrow — fine because x outlives use
    let z = x;               // copy, NOT a borrow
    println!("{x} {y} {z}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(first_word("one two three"), "one");
        assert_eq!(first_word(""), "");
    }
}