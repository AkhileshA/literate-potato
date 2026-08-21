# L2 — async/await with Tokio

**Example:** `cargo run --bin async_tokio`

Async lets **one thread interleave many tasks** while they wait on I/O —
network, database, files, timers. Instead of an OS thread per operation, you
get lightweight *tasks* multiplexed onto a few threads.

---

## 1. What is a future?

An `async fn` doesn't run when called — it returns a **future**: a value that
represents "work to be done later".

```rust
async fn say_hello() -> String {
    "hello from async!".to_string()
}
```

Calling `say_hello()` returns a future; the body runs only when the future is
**driven**. The way to drive it is `.await`:

```rust
let greeting = say_hello().await;
println!("{greeting}");
```

`.await` suspends the *task* (not the OS thread!) until the future completes.
While suspended, the runtime runs other tasks on the same thread. That's the
whole trick: **waiting is free — the thread does other work meanwhile.**

## 2. Setting up the runtime: `#[tokio::main]`

```rust
#[tokio::main]
async fn main() {
    // ...await things here
}
```

Tokio is a *runtime* — it schedules tasks onto threads. `#[tokio::main]`
expands into a normal `fn main` that starts the runtime and runs your async
`main` inside it. Without a runtime, `.await` does nothing.

## 3. Concurrency: `join!` and `spawn`

### `tokio::join!` — run several futures together

```rust
let (a, b) = tokio::join!(fetch("a"), fetch("b"));
println!("joined futures: {a} and {b}");
```

`join!` awaits *all* of its futures concurrently and returns their outputs as
a tuple. Total time ≈ `max(a, b)`, not `a + b` — the two `sleep`s overlap.

### `tokio::spawn` — independent tasks on the runtime

```rust
let mut handles = vec![];
for i in 0..3 {
    handles.push(tokio::spawn(async move {
        let v = slow_square(i).await;
        println!("spawned task {i} -> {v}");
    }));
}
for h in handles {
    let _ = h.await; // wait for each task to finish
}
```

- `tokio::spawn` schedules the closure's future onto the runtime as an
  independent task; it returns a `JoinHandle` you can `.await`.
- `async move` moves captured values into the future (same reasoning as
  thread `move` closures).
- Tasks run *concurrently*, interleaving at every `.await` point.

### A classic `sleep` demo

```rust
tokio::time::sleep(Duration::from_millis(100)).await;
println!("main done");
```

During that `sleep`, the runtime runs any other ready tasks — including the
spawned ones above. Remove the `join!`/`spawn` and the program is purely
sequential; add them and it finishes in roughly the *max* of all delays.

## 4. Mental model

|                | `std::thread`                    | Tokio async                |
|----------------|----------------------------------|----------------------------|
| Best for       | CPU-heavy parallelism            | many I/O waits             |
| Unit of work   | OS thread (~1 MB stack)          | task on a thread (cheap)   |
| Creation cost  | high                             | low                        |
| Concurrency    | ~1:1 with threads                | many tasks per thread      |
| Sharing        | `Arc<Mutex<T>>`                  | `Arc<Mutex<T>>` also fine  |

**Rule of thumb:** blocking (CPU work, synchronous sleep, sync file I/O)
belongs on threads; waiting on I/O belongs in async. Don't do slow blocking
work inside async tasks — it stalls the whole runtime thread.

---

## Exercises

1. Turn the square-pipeline from Unit 04 L1 into async: `tokio::spawn` a
   task per number, `JoinHandle::await` each, sum the results.
2. `tokio::join!` two `fetch`-like futures that sleep 20ms and 50ms; verify
   the total wall time is ~50ms (not 70ms).
3. (Stretch) Use `tokio::join_all` from `futures` (or fold a `Vec` of
   handles) to await a dynamic number of tasks.

### Solutions

1.
   ```rust
   #[tokio::main]
   async fn main() {
       let mut handles = vec![];
       for i in 0..8 {
           handles.push(tokio::spawn(async move { i * i }));
       }
       let mut total = 0;
       for h in handles {
           total += h.await.unwrap();
       }
       println!("total: {total}");
   }
   ```
2.
   ```rust
   let start = std::time::Instant::now();
   let _ = tokio::join!(sleep_async(20), sleep_async(50));
   println!("elapsed: {:?}", start.elapsed()); // ~50ms
   ```
3.
   ```rust
   let handles: Vec<_> = (0..8).map(|i| tokio::spawn(async move { i * i })).collect();
   let mut total = 0;
   for r in tokio::join_all(handles).await {
       total += r.unwrap();
   }
   // tokio::join_all lives in the `futures` crate
   ```

## Checkpoint

- [ ] I can explain why `async fn` returns a future and what `.await` does
- [ ] I can write a `#[tokio::main]` program with `join!` and `spawn`
- [ ] I know when async beats threads (I/O-bound) and when it doesn't (CPU)
- [ ] I can share state safely across tasks (`Arc<Mutex<T>>`)
