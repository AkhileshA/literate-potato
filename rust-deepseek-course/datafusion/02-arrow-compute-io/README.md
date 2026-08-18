# Unit 02 — Arrow Compute & IO

**Examples:** `arrow_compute`, `arrow_ipc`, `arrow_parquet`

Now you can *do things* to columns: vectorized math, filtering, sorting —
and move data around in IPC and Parquet files.

## Lessons

### L1. Compute kernels
Run: `cargo run --bin arrow_compute`

- **Kernels** operate on whole arrays at once (SIMD-friendly).
- `add` (element-wise `+`), `gt`/`lt`/`eq` comparisons (note arrow 58's
  `Datum` API: pass arrays or `Scalar::new(...)`), `filter`, `cast`,
  `sort`, `take` (gather by index).
- Composition: `filter` a column using a `BooleanArray` produced by `gt`.

### L2. IPC — stream/file interchange
Run: `cargo run --bin arrow_ipc`

- `FileWriter` / `FileReader`: near-zero-copy serialization of batches.
- Ideal for in-process or local-file handoffs; round-trips values exactly.

### L3. Parquet — compressed columnar files
Run: `cargo run --bin arrow_parquet`

- `ArrowWriter` writes batches; `ParquetRecordBatchReaderBuilder` reads them.
- Parquet is DataFusion's default file format and the industry standard for
  columnar storage.

## Mental model

```
Row data  --builders-->  RecordBatch  --kernels-->  computed RecordBatch
                              |  --IPC/Parquet-->   files / other processes
```

## Practice

1. Take a Float64 column, `filter` to values > 0, `sort` descending, and
   compute `sum` (see `arrow::compute::kernels::aggregate::sum`).
2. Write 100k rows to Parquet, read them back, compare `num_rows`.
3. Write two batches to one IPC file and read both back.