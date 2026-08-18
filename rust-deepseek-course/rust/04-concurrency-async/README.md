# Unit 04 — Concurrency & Async

**Examples:** `threads`, `async_tokio`

Parallel and concurrent programming, safely. Two mental models:
`std::thread` for CPU-bound parallelism, and async (Tokio) for IO-bound
concurrency.

## Lessons

### L1. Threads, channels, Arc
Run: `cargo run --bin threads`

- `thread::spawn` + `JoinHandle::join()`.
- `mpsc` channels — multi-producer, single-consumer message passing.
- `Send`/`Sync` guarantees what you may share between threads.
- `Arc<T>` shares read-only ownership; `Mutex` shares mutation.

### L2. async/await with Tokio
Run: `cargo run --bin async_tokio`

- `async fn` returns a *future*; `.await` drives it.
- `tokio::main` sets up the async runtime.
- `tokio::join!` runs futures together; `tokio::spawn` runs tasks concurrently.
- Async shines for many *blocking-less* IO operations (db, http, files) on few threads.

## Comparison table

| Concern             | Threads (`std::thread`) | Async (Tokio) |
|---------------------|------------------------|----------------|
| Best for            | CPU-heavy parallelism  | many IO waits  |
| Unit of work        | OS thread              | task on a thread |
| Data sharing        | `Arc<Mutex<T>>`        | `Arc<Mutex<T>>` also fine |
| Concurrency ratio   | ~1:1 threads           | many→few threads |

## Practice

1. Spawn 8 threads, each squaring `i` and sending results over a channel.
2. Turn the above into an async version with `tokio::spawn` and `tokio::join_all`.
3. Use `Arc<Mutex<Vec>>` to collect results from many threads.