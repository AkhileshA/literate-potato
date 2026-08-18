//! Unit 03 — Lesson 1: collections.
//!
//! > Run: `cargo run --bin collections`
//!
//! `Vec`, `String`, and `HashMap` cover most everyday data munging in Rust.

use std::collections::HashMap;

fn main() {
    vectors();
    strings();
    hash_maps();
    misc();
}

fn vectors() {
    // `Vec<T>`: growable, contiguous, owned.
    let mut v: Vec<i32> = vec![];       // empty with a hint
    v.push(1);
    v.push(2);
    v.push(3);

    let mut v2 = vec![10, 20, 30];      // macro style

    // Indexing (panics out of range) vs `.get` (Option — safe).
    let first = v[0];
    let maybe = v.get(10);               // None

    // `.iter()` borrows elements; `.iter_mut()` allows editing them.
    for x in v.iter() {
        let _ = x;                        // &i32
    }
    for x in &mut v2 {                    // sugar for v2.iter_mut()
        *x *= 2;
    }

    println!("len={}, first={first}, maybe={maybe:?}, v2={v2:?}", v.len());
}

fn strings() {
    // `&str` = borrowed view; `String` = owned, mutable UTF-8.
    let mut s = String::from("hello");
    s.push(' ');
    s.push_str("world");
    s.push_str("! ");

    // Build via format!
    let n = 3;
    s.push_str(&format!("it's {} degrees", n));

    // Iterating — bytes vs chars (ASCII doesn't matter, UTF-8 does).
    let mut counts = 0;
    for _ in s.chars() {
        counts += 1;
    }

    println!("s = {s:?}, len={} chars", counts);
}

fn hash_maps() {
    // `HashMap<K, V>`: key -> value lookup table.
    let mut scores = HashMap::new();
    scores.insert("alice", 50);
    scores.insert("bob", 60);

    // `entry` + `or_insert` is the friendly upsert idiom.
    scores.entry("alice").or_insert(0);          // 50 already present → keep
    scores.entry("carol").or_insert(10);         // new key → insert 10

    // Look up returns Option<&V>.
    if let Some(score) = scores.get("alice") {
        println!("alice scored {score}");
    }

    // Iterate.
    for (name, score) in &scores {
        println!("{name} -> {score}");
    }
}

fn misc() {
    let s = "a,b,c,d";
    let parts: Vec<&str> = s.split(',').collect();
    let joined = parts.join("/");
    println!("parts={parts:?}, joined={joined}");
}