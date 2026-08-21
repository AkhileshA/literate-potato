# L2 — IPC: stream & file interchange

**Example:** `cargo run --bin arrow_ipc`

The **Arrow IPC** format serializes arrays with near-zero-copy reads — the
on-disk layout mirrors the in-memory layout. It's the fastest way to hand
batches between processes, or to store data as "Feather" (Arrow) files.

---

## 1. Writing a batch to an IPC file

```rust
use arrow::ipc::{reader::FileReader, writer::FileWriter};
use std::fs::File;

let path = "/tmp/arrow_example.arrow";
let file = File::create(path)?;
let mut writer = FileWriter::try_new(file, &schema)?;
writer.write(&batch)?;
writer.finish()?;
```

- `FileWriter` takes ownership of the `File` and the schema.
- `write(&batch)` appends one batch (call it as often as you like).
- `finish()` writes the footer and flushes — *required*, don't skip it.

The file format (vs the streaming format) starts with a magic footer that
allows **random access** — the reader can seek to any batch. That's what
makes `FileReader` (below) possible.

## 2. Reading it back

```rust
let file = File::open(path)?;
let reader = FileReader::try_new(file, None)?;   // None = use embedded schema

let mut results = Vec::new();
for maybe in reader {
    results.push(maybe?);        // Iterator of Result<RecordBatch>
}
```

The reader is an iterator over `Result<RecordBatch>` — same pattern you'll
see for Parquet and DataFusion streams.

## 3. Verifying the round-trip

```rust
let orig = batch.column(0).as_any().downcast_ref::<Int64Array>().unwrap();
let got = results[0].column(0).as_any().downcast_ref::<Int64Array>().unwrap();
assert_eq!(orig, got);
```

IPC round-trips values **exactly** — types, nulls, metadata all survive.
Because the wire layout is (almost) the memory layout, serializing is memcpy
plus a header, and deserializing is a zero-copy *view* into the buffer when
the byte order matches.

**When to use what:**

| Format | Shape | Use it for |
|--------|-------|------------|
| IPC file | seekable, footer | files you re-read, random batch access |
| IPC stream | append-only | pipelines, sockets, one-directional handoffs |
| Parquet | compressed columnar | storage on disk (lesson 3) |

---

## Exercises

1. Write **two** batches to one file, read them back, and print
   `results.len()`.
2. Round-trip a batch containing a null value and confirm `is_null` survives.
3. (Stretch) Use `IpcStreamWriter`/`IpcStreamReader` on the same data and
   compare the file sizes.

### Solutions

1. Call `writer.write(&batch1)?; writer.write(&batch2)?;` before `finish()`;
   `reader` then yields two batches.
2. Build with a `*Builder` + `append_null()`, write, read, then
   `assert!(got.is_null(1))` on the returned column.
3. `IpcStreamWriter` has no footer, so it's slightly smaller; reads must be
   sequential (no seeking to batch N).

## Checkpoint

- [ ] I can write a batch with `FileWriter` and `finish()`
- [ ] I can read it back with `FileReader` as an iterator
- [ ] I can verify a value-exact round trip with `assert_eq!`
- [ ] I know when to pick IPC vs Parquet
