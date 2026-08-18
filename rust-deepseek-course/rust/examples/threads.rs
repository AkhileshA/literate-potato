//! Unit 04 — Lesson 1: threads, channels, Send/Sync, Arc.
//!
//! > Run: `cargo run --bin threads`
//!
//! `std::thread` for OS threads. `mpsc` for message passing channels.
//! `Arc` (atomic reference count) shares data safely across threads.

use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

fn main() {
    spawn_join();
    channels();
    shared_arc();
}

fn spawn_join() {
    // `thread::spawn` takes a closure. `join` waits and returns its Result.
    let handle = thread::spawn(|| {
        for i in 0..5 {
            println!("child says {i}");
            thread::sleep(Duration::from_millis(10));
        }
        // return a value from the thread if we like
        7
    });
    for i in 0..3 {
        println!("main says {i}");
        thread::sleep(Duration::from_millis(10));
    }
    let result = handle.join().expect("child panicked");
    println!("child returned {result}");
}

fn channels() {
    // mpsc = multiple producer, single consumer.
    let (tx, rx) = mpsc::channel();

    let tx2 = tx.clone();
    let p1 = thread::spawn(move || {
        tx.send("from producer 1").unwrap();
    });
    let p2 = thread::spawn(move || {
        tx2.send("from producer 2").unwrap();
    });
    // drop(tx) is optional; the clone is held by p2 so channel stays open.

    // Main is the sole consumer:
    for msg in rx {
        println!("received: {msg}");
    }
    let _ = p1.join();
    let _ = p2.join();
}

fn shared_arc() {
    // Arc hands out read-only shared ownership across threads.
    let data = Arc::new(vec![1, 2, 3]);
    let mut handles = vec![];

    for i in 0..3 {
        let data = Arc::clone(&data); // increment refcount for this thread
        handles.push(thread::spawn(move || {
            let sum: i32 = data.iter().sum(); // read the shared data
            println!("thread {i} sees sum {sum}");
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
}