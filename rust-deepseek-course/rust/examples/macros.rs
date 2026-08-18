//! Unit 05 — Lesson 1: declarative macros (`macro_rules!`).
//!
//! > Run: `cargo run --bin macros`
//!
//! `macro_rules!` matches a token pattern and expands to code at compile time.
//! A tiny taste of metaprogramming.

// A super simple macro that just prints.
macro_rules! shout {
    ($msg:expr) => {
        println!("{}!!", stringify!($msg))
    };
}

// A macro that computes repeated addition (illustrates `$x:expr` repetition).
macro_rules! sum {
    ($($x:expr),* $(,)?) => {
        {
            let mut total = 0;
            $( total += $x; )*
            total
        }
    };
}

fn main() {
    shout!(42);                   // stringify! prints the expression tokens

    let s1 = sum!(1, 2, 3);     // 6
    let s2 = sum!(1, 2, 3, 4, 5); // 15
    println!("s1={s1} s2={s2}");

    // The classic teaching macros:
    println!("vec! macro: {:?}", vec![1,2,3]);
}

// Tests that macros expand at compile time into real code.
#[cfg(test)]
mod tests {
    #[test]
    fn sum_works() {
        assert_eq!(sum!(1, 2, 3), 6);
    }
}