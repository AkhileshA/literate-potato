//! Unit 04 — Lesson 2: async/await with Tokio.
//!
//! > Run: `cargo run --bin async_tokio`
//!
//! Async lets one thread interleave many tasks. `#[tokio::main]` sets up a
//! runtime; `.await` yields while the OS does IO; `tokio::spawn` runs tasks
//! concurrently.

use std::time::Duration;

// `#[tokio::main]` expands into a `fn main` that runs an async runtime.
#[tokio::main]
async fn main() {
    // `async fn` returns a *future*. `.await` drives it to completion.
    let greeting = say_hello().await;
    println!("{greeting}");

    // Concurrency: run two futures at once, awaiting the result.
    let (a, b) = tokio::join!(fetch("a"), fetch("b"));
    println!("joined futures: {a} and {b}");

    // Spawn tasks that run independently on the runtime.
    let mut handles = vec![];
    for i in 0..3 {
        handles.push(tokio::spawn(async move {
            let v = slow_square(i).await;
            println!("spawned task {i} -> {v}");
        }));
    }
    for h in handles {
        let _ = h.await; // wait for each task
    }

    // `sleep` yields; the runtime schedules other tasks meanwhile.
    tokio::time::sleep(Duration::from_millis(100)).await;
    println!("main done");
}

async fn say_hello() -> String {
    "hello from async!".to_string()
}

async fn fetch(name: &'static str) -> String {
    // Pretend network/db call.
    tokio::time::sleep(Duration::from_millis(20)).await;
    format!("result-of-{name}")
}

async fn slow_square(n: i64) -> i64 {
    tokio::time::sleep(Duration::from_millis(10)).await;
    n * n
}