//! Unit 03 — Lesson 3: error handling with `Result<T, E>` and `?`.
//!
//! > Run: `cargo run --bin errors`
//!
//! `Result` is Rust's way to represent a value that may *succeed* (`Ok`) or
//! *fail* (`Err`). The `?` operator propagates the error to the caller — the
//! backbone of real-world Rust.

/// Parse a "name:age" line. This function returns a `Result`:
/// - `Ok(i32)` — the passed age
/// - `Err(String)` — a human-readable failure
///
/// `?` short-circuits: on `Err`, return it now; otherwise unwrap the value.
fn parse_age(line: &str) -> Result<i32, String> {
    // split_once gives Option<(&str, &str)>. We `map_err` a None into an Err.
    let (_, age_str) = line
        .split_once(':')
        .ok_or_else(|| format!("missing ':' in {line:?}"))?;

    // `parse` gives Result<i32, ParseIntError>. `?` converts its error type
    // into our Err(String) automatically via From + `?`.
    let age: i32 = age_str.trim().parse().map_err(|e: std::num::ParseIntError| e.to_string())?;

 Ok(age)
}

fn main() {
    // Option 1: match to handle each case explicitly.
    match parse_age("alice: 30") {
        Ok(age) => println!("alice is {age}"),
        Err(e) => println!("invalid: {e}"),
    }

    // Option 2: propagate errors with `?` in a fallible fn...
    // (main returns (), so we use match / let-else below.)
    let _r = read_first_age("nonexistent-file.txt");
    println!("read_first_age returned: {_r:?}");

    // let-else: fast-paths out on Err.
    let Ok(age) = parse_age("bob: 25") else {
        println!("bob line is bad!");
        return;
    };
    println!("bob is {age}");

    // helper that actually reads a file (kept out of the happy path)
    let _ = fs_err_example();
}

/// A function that returns Result and uses `?` throughout.
fn read_first_age(path: &str) -> Result<i32, String> {
    use std::fs;
    let contents = fs::read_to_string(path).map_err(|e| e.to_string())?;
    parse_age(contents.lines().next().unwrap_or(""))
}

fn fs_err_example() -> Result<(), String> {
    // Real file IO returns io::Result. We map to a String error for display.
    let text = std::fs::read_to_string("data/people.txt")
        .map_err(|e| e.to_string())?;
    let age = parse_age(text.lines().next().unwrap_or(""))?;
    println!("read from disk: age {age}");
    Ok(())
}