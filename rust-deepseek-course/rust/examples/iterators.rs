//! Unit 03 — Lesson 2: iterators & closures.
//!
//! > Run: `cargo run --bin iterators`
//!
//! Iterators are lazy, chainable transformations over data. Closures are the
//! inline functions passed to them.

fn main() {
    let data = vec![1, 2, 3, 4, 5, 6];

    // `.iter()` borrows; `.map` transforms; `.filter` keeps some.
    let doubled: Vec<i32> = data.iter().map(|x| x * 2).collect();
    let evens: Vec<i32> = data.iter().copied().filter(|x| x % 2 == 0).collect();

    // `.sum`, `.max`, `.min`, `.count` reduce.
    let total: i32 = data.iter().sum();
    let biggest = data.iter().max().copied().unwrap_or(-1);

    // Closures can capture the environment (here: `offset` by reference).
    let offset = 100;
    let shifted: Vec<i32> = data.iter().map(|x| x + offset).collect();

    // Use `move` to take owned copy when sending to a thread (later lessons).
    let name = String::from("totals");
    let _owned_closure = move || println!("{name}"); // consumes name

    // `fold` accumulates with a custom seed.
    let product = data.iter().fold(1, |acc, x| acc * x);

    // `filter_map` combines filter + map in one pass; `flat_map` flattens.
    let parsed: Vec<i32> = ["1", "oops", "3"]
        .iter()
        .filter_map(|s| s.parse::<i32>().ok())
        .collect();

    let nested = vec![vec![1, 2], vec![3, 4]];
    let flat: Vec<i32> = nested.iter().flatten().copied().collect();

    println!("doubled={doubled:?}\nevans={evens:?}\nsum={total} max={biggest}");
    println!("shifted={shifted:?} product={product} parsed={parsed:?} flat={flat:?}");
}