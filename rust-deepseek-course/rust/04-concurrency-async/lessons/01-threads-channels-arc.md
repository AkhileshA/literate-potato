# L1 — Threads, channels & `Arc`

**Example:** `cargo run --bin threads`

`std::thread` gives you OS threads — one per hardware core for CPU-bound
parallelism. This lesson covers the three tools you need: spawning threads,
passing messages (`mpsc`), and sharing read-only data (`Arc`).

---

## 1. `thread::spawn` and `join`

```rust
use std::thread;
use std::time::Duration;

let handle = thread::spawn(|| {
    for i in 0..5 {
        println!("child says {i}");
        thread::sleep(Duration::from_millis(10));
    }
    7 // return a value from the thread
});
```

- `thread::spawn` takes a **closure** that runs on a new OS thread.
- The closure **must capture everything by value** — that's why you write
  `move` when it uses variables from outside (Unit 03 Lesson 2).
- It returns a `JoinHandle`, which gives you `join()`:

```rust
let result = handle.join().expect("child panicked"); // blocks until done
println!("child returned {result}");
```

`join()` waits for the thread and returns `Result<T, Box<dyn Any>>` — a panic
inside the thread doesn't crash the program; it surfaces here.

The two threads interleave (order is non-deterministic — run the example a
few times to see it).

## 2. Channels: `mpsc` (multiple producer, single consumer)

```rust
use std::sync::mpsc;

let (tx, rx) = mpsc::channel();   // (transmitter, receiver)

let tx2 = tx.clone();             // a second producer handle
let p1 = thread::spawn(move || tx.send("from producer 1").unwrap());
let p2 = thread::spawn(move || tx2.send("from producer 2").unwrap());

// Main is the sole consumer — iterate until ALL senders are dropped:
for msg in rx {
    println!("received: {msg}");
}
p1.join().unwrap();
p2.join().unwrap();
```

Key facts:

- `tx.send(v)` moves `v` into the channel; `rx.recv()` blocks until a message
  arrives.
- **Multiple producers** via `tx.clone()`, **one consumer** (`rx` is not
  cloneable). The channel is FIFO.
- `for msg in rx` blocks and iterates until every sender is dropped — that's
  the "channel is closed" signal.
- This gives you safe communication **without locks**: threads never touch
  shared memory, they pass ownership of values.

## 3. `Send` and `Sync` — what may cross threads

Two marker traits (no methods, just guarantees) govern all of this:

- **`Send`** — the value's ownership may be *moved* to another thread
  (`String`, `i32`, `mpsc::Sender` are `Send`). Closures given to
  `thread::spawn` must be `Send`.
- **`Sync`** — the value may be *shared* by reference between threads
  (`&i32` is `Sync` when `i32` is `Sync`).

`Rc<T>` is **not** `Send`/`Sync` — its reference count isn't thread-safe.
This is why you see `Arc` (below) everywhere in multithreaded Rust. The
compiler enforces these at compile time; if you try to send an `Rc` to a
thread, the code simply doesn't compile.

## 4. `Arc<T>`: shared read-only ownership

`Arc` = **atomic reference count**: multiple owners of the same heap value,
each incrementing/decrementing a shared counter (atomically — safe across
threads). When the last clone drops, the value is freed.

```rust
use std::sync::Arc;

let data = Arc::new(vec![1, 2, 3]);
let mut handles = vec![];

for i in 0..3 {
    let data = Arc::clone(&data);      // bump the refcount for this thread
    handles.push(thread::spawn(move || {
        let sum: i32 = data.iter().sum(); // read-only use — fine
        println!("thread {i} sees sum {sum}");
    }));
}
for h in handles {
    h.join().unwrap();
}
```

- `Arc::clone(&data)` creates another owner — cheap, no deep copy.
- Every thread gets its own clone via `move`, so the original outlives none
  of them.
- `Arc` alone only allows **read-only** sharing. To share *mutable* state,
  combine with `Mutex<T>`: `Arc<Mutex<T>>` gives lock-guarded mutation
  (`lock()` returns a guard you can mutate through). We'll see that pattern
  in the exercises.

**Rule of thumb:** pass messages (channels) when you can; share state
(`Arc<Mutex<...>>`) when you must.

## Comparison with async

`std::thread` maps ~1:1 to OS threads — great for CPU-heavy work, costly at
high counts. If your threads mostly *wait* (I/O), async (Unit 04 Lesson 2)
is more efficient. The `Send`/`Sync` knowledge transfers directly.

---

## Exercises

1. Spawn 8 threads, each squaring `i`, sending results over a channel; sum
   them in the consumer.
2. `Arc<Mutex<Vec<i32>>>`: collect results from many threads by pushing.
3. (Stretch) Predict what happens if you `drop(tx)` early — then try it.

### Solutions

1.
   ```rust
   let (tx, rx) = mpsc::channel();
   let mut handles = vec![];
   for i in 0..8 {
       let tx = tx.clone();
       handles.push(thread::spawn(move || {
           tx.send(i * i).unwrap();
       }));
   }
   drop(tx); // all senders now in threads; rx iteration can end
   let total: i32 = rx.iter().sum();
   for h in handles { h.join().unwrap(); }
   println!("sum of squares: {total}");
   ```
   Note the `drop(tx)` — without it the channel never closes and `rx.iter()`
   blocks forever.
2.
   ```rust
   use std::sync::{Arc, Mutex};
   let results = Arc::new(Mutex::new(Vec::new()));
   let mut handles = vec![];
   for i in 0..8 {
       let results = Arc::clone(&results);
       handles.push(thread::spawn(move || {
           results.lock().unwrap().push(i * i);
       }));
   }
   for h in handles { h.join().unwrap(); }
   println!("{:?}", results.lock().unwrap());
   ```
3. The first `send` after all senders dropped returns `Err` (channel closed),
   and `rx` iteration ends — the consumer's `for` loop exits once every
   sender is dropped.

## Checkpoint

- [ ] I can spawn threads and `join` them for results
- [ ] I can set up an mpsc channel with multiple producers
- [ ] I can explain `Send` vs `Sync` in one sentence each
- [ ] I can share read-only data with `Arc` and know when to add `Mutex`
