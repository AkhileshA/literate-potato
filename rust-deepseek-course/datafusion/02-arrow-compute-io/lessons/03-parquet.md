# L3 — Parquet: compressed columnar files

**Example:** `cargo run --bin arrow_parquet`

**Parquet** is the open, compressed, columnar file format from the Hadoop
world — and the default storage format for DataFusion and most modern data
stacks. It compresses well *because* it's columnar: same-typed values stored
together compress far better than interleaved rows.

---

## 1. Writing with `ArrowWriter`

```rust
use parquet::arrow::{ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder};
use std::fs::File;

let file = File::create(path)?;
let mut writer = ArrowWriter::try_new(file, schema.clone(), None)?;
writer.write(&batch)?;
writer.close()?;
```

The API mirrors IPC — write batches, close the writer — but what lands on
disk is quite different:

- columns are split into **column chunks** and each chunk is encoded
  (dictionary, RLE, delta…) and **compressed** (snappy, zstd, lz4…).
- the default writer options pick a sensible dictionary + snappy combo; the
  `None` parameter is where you'd pass `WriterProperties` to choose codecs,
  row-group sizes, and statistics.

## 2. Reading with `ParquetRecordBatchReaderBuilder`

```rust
let file = File::open(path)?;
let builder = ParquetRecordBatchReaderBuilder::try_new(file)?;
println!("parquet schema:\n{}", builder.schema());   // note the LogicalTypes

let reader = builder.build()?;
for maybe in reader {
    let b = maybe?;
    println!("batch with {} rows:\n{}", b.num_rows(), /* pretty format */);
}
```

Observations:

- The **schema on read** comes from the file (your types, plus Parquet's
  logical-type annotations).
- `build()` gives an iterator of `Result<RecordBatch>` — reading is lazy and
  the reader only decodes the row groups it must serve.
- Because the format stores statistics per chunk, readers can skip entire
  row groups when filters don't match — that's the basis of Parquet
  **predicate pushdown** in DataFusion.

## 3. Why DataFusion defaults to Parquet

1. **Compression** — 5–10x smaller than raw, helped by columnar layout.
2. **Schema evolution** — add columns, old files still read.
3. **Projection pushdown** — a query touching 2 of 100 columns reads 2
   columns of data, not rows.
4. **Ecosystem-wide** — Spark, DuckDB, pandas, Iceberg all read it.

The flow you'll use all over the rest of the course:

```
RecordBatch --ArrowWriter--> file.parquet --ReaderBuilder--> RecordBatch
```

---

## Exercises

1. Write a batch with a *null* in it and verify `null_count()` survives the
   round trip.
2. Inspect the file size of `/tmp/example.parquet` vs the same data written
   as IPC (from lesson 2) — which is smaller?
3. (Stretch) Pass `WriterProperties` with `zstd` compression to
   `ArrowWriter::try_new` and re-compare sizes.

### Solutions

1. Read back and assert `b.column(1).null_count() == 1` (or whatever you
   wrote).
2. Parquet wins for typical data — e.g. the 3-row example compresses the
   repeated strings away (dictionary encoding) whereas IPC stores them
   verbatim.
3.
   ```rust
   use parquet::file::properties::WriterProperties;
   let props = WriterProperties::builder()
       .set_compression(parquet::basic::Compression::ZSTD)
       .build();
   let mut writer = ArrowWriter::try_new(file, schema.clone(), Some(props))?;
   ```

## Checkpoint

- [ ] I can write and read batches with `ArrowWriter` / `ParquetRecordBatchReaderBuilder`
- [ ] I know how column chunks + statistics enable pushdown and skipping
- [ ] I can explain why Parquet compresses better than row formats
- [ ] I can pass `WriterProperties` to tune compression
