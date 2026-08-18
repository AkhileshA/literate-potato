//! Unit 01 — Lesson 2: functions, control flow, structs, enums, Option.
//!
//! > Run: `cargo run --bin basics_ownership`
//!
//! Functions and pattern matching are the core building blocks of Rust.
//! `struct` groups named fields; `enum` models *one-of* alternatives.

fn main() {
    let area = rectangle_area(3.0, 4.0);
    println!("area = {area}");

    control_flow(7);
    structs_enums();
    match_option();
}

/// Functions: parameters are typed, returns are the final expression (no `return`,
/// no semicolon). The trailing `-> f64` is the return type.
fn rectangle_area(w: f64, h: f64) -> f64 {
    w * h // last expression is returned
}

fn control_flow(n: i32) {
    // `if` is an expression in Rust — it yields a value.
    let msg = if n > 5 {
        "big"
    } else if n > 0 {
        "small positive"
    } else {
        "zero or negative"
    };

    // `for` over ranges and collections. `..` is inclusive of start, exclusive of end.
    let mut sum = 0;
    for i in 0..=5 {
        sum += i; // 0+1+2+3+4+5
    }

    // `while` and `loop` (infinite, breakable).
    let mut x = 3;
    while x > 0 {
        x -= 1;
    }
    let mut y = 0;
    loop {
        y += 1;
        if y >= 3 {
            break; // break out of `loop` when ready
        }
    }

    println!("{msg}, 0..=5 sum={sum}, x={x}, y={y}");
}

struct Point {
    x: f64,
    y: f64,
}

enum Direction {
    North,
    East,
    // enum variants can hold data
    South(String), // e.g. a compass tip label
    West { distance: u32 }, // named fields on a variant
}

fn structs_enums() {
    let p = Point { x: 10.0, y: 20.0 };
    println!("point = ({}, {})", p.x, p.y);

    let d = Direction::South("lower".to_string()); // carrying data
    match d {
        Direction::North => println!("going North"),
        Direction::East => println!("going East"),
        Direction::South(tip) => println!("going South ({tip})"),
        Direction::West { distance } => println!("going West {distance}"),
    }
}

fn match_option() {
    // `Option<T>`: Some(value) or None. The safe replacement for null.
    let maybe: Option<i32> = Some(5);

    // `match` is exhaustive — every case must be handled.
    let doubled = match maybe {
        Some(v) => v * 2,
        None => 0,
    };

    // Shortcuts: `unwrap` panics on None; `unwrap_or` gives a default.
    let fallback = maybe.unwrap_or(100);

    println!("doubled={doubled}, fallback={fallback}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_math() {
        assert_eq!(rectangle_area(2.0, 3.0), 6.0);
    }

    #[test]
    fn option_gives_some() {
        assert_eq!(Some(5).unwrap_or(0), 5);
    }
}