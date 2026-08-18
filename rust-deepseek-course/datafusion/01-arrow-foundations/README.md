# Unit 01 — Arrow Foundations

**Examples:** `arrow_hello`, `arrow_builders`, `arrow_schema`

Learn the core Arrow data model: **typed columns**, **schemas**, **builders**,
null handling, and the buffer layout underneath.

## Lessons

### L1. Arrays & RecordBatches
Run: `cargo run --bin arrow_hello`

- `Int32Array` / `StringArray`: typed, contiguous, in-memory columns.
- `Schema` + `Field`: names and types describing the data.
- `RecordBatch`: schema + one array per column. **Columnar layout** is the
  whole point — analytics reads columns, not rows.
- Reading values back with `downcast_ref` and index access.

### L2. Builders & nullability
Run: `cargo run --bin arrow_builders`

- Builders (`Int64Builder`, `StringBuilder`, `BooleanBuilder`) fill arrays a
  value at a time — the norm when constructing real data.
- `append_null()` gives you missing values; `null_count()` tells you how many.
- `StructBuilder` for nested rows.

### L3. Schemas, metadata & layout
Run: `cargo run --bin arrow_schema`

- `Field::with_metadata` and schema-level metadata (units, provenance…).
- The physical layout: validity bitmap + data buffers — why `null` costs 1 bit
  per row and columns are SIMD-friendly.

## Key vocabulary

| Term | Meaning |
|------|---------|
| `Array` | one typed column of values |
| `RecordBatch` | N columns sharing a row count (the unit DataFusion streams) |
| `DataType` | the type of an array (Int32, Utf8, Float64, List…) |
| `Schema` | ordered fields + metadata for a batch/table |
| Builder | incremental way to construct arrays with nulls |

## Practice

1. Build a `RecordBatch` with 4 columns: `id: Int32`, `name: Utf8`,
   `score: Float64` (with one null), `pass: Boolean`.
2. Use a `StructBuilder` to make an array of `{x: f64, y: f64}` points.
3. Print `num_rows`, `num_columns`, and iterate one column's values.