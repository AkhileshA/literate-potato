# Rust & Apache Arrow / DataFusion Course

A structured path from **absolute beginner to advanced** in two tracks:

1. **[The Rust programming language](rust/README.md)** — language fundamentals through high-performance systems programming.
2. **[Apache Arrow & DataFusion](datafusion/README.md)** — in-memory columnar analytics and the DataFusion SQL query engine.

Each topic lives in a numbered **unit** with a `lessons/` folder of markdown lessons and runnable examples (several examples per lesson in `examples/`).

## Layout

```
rust-deepseek-course/
├── rust/            # Rust language track (5 units)
│   ├── README.md
│   ├── examples/    # A Cargo package of runnable examples
│   └── 01-basics/ …
└── datafusion/      # Arrow + DataFusion track (6 units)
    ├── README.md
    ├── examples/
    ├── 01-arrow-foundations/ …
    └── 06-external-data-sources/   # Kafka, Postgres, Oracle + docker-compose
```

## How to run the code

Each track ships its own Cargo package (in `examples/`) so every code sample is
real, compilable, and runnable.

```bash
# Run every Rust example sequentially
cd rust/examples
cargo run --release --bin basics_hello

# Or run a framework-provided example
cargo run --example traits_generics

# DataFusion track
cd datafusion/examples
cargo run --bin df_hello
```

Use `cargo run --bin <name>` with the name written at the top of each source file,
or `--example` for `examples/*.rs` files. See each unit's README for the full list.

## Learning loop (recommended)

1. Read one lesson.
2. Open the matching example.
3. Modify the code and re-run **before** reading the next lesson.
4. Write your own small program combining the concepts.

> Tip: `cargo run --bin <name> 2>&1 | less` is handy for long output, and
> `cargo test` will run the unit tests embedded in the examples.

Happy learning!