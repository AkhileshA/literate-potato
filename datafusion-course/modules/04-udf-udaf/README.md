# Module 04 — Custom functions (UDF & UDAF)

## Run it

```bash
cargo run -p module-04-udf-udaf
```

## What you learn

DataFusion ships ~250 functions, but real systems always need a few custom ones.
You can register two kinds:

### Scalar UDF — `f(row) -> value`

```rust
let discount = create_udf(
    "discount",
    vec![DataType::Float64, DataType::Float64], // signature
    DataType::Float64,                          // return type
    Volatility::Immutable,
    Arc::new(|args: &[ColumnarValue]| { /* ... */ }),
);
ctx.register_udf(discount);
```

The implementation receives **`ColumnarValue`s** (either a full `ArrayRef` or a
broadcast `Scalar`) and must handle both. Callable from SQL (`discount(price, 0.1)`)
or the DataFrame API (`udf.call(vec![col("price"), lit(0.1)])`).

### Aggregate UDAF — `f(column) -> value`

```rust
ctx.register_udaf(create_udaf(
    "geomean",
    vec![DataType::Float64],
    Arc::new(DataType::Float64),
    Volatility::Immutable,
    Arc::new(|| Ok(Box::new(GeoMeanAccumulator::default()))),
    Arc::new(vec![DataType::Int64, DataType::Float64]), // accumulator state
));
```

The `Accumulator` defines how to:
- `update_batch` — fold a batch of rows into local state (runs in parallel per
  partition),
- `merge_batch` — combine per-partition states,
- `evaluate` — produce the final value,
- `state` — expose the state for merging.

### Volatility

`Immutable` (same inputs → same output, cacheable), `Stable` (constant within a
query), or `Volatile` (e.g. `random()`, `now()`).

## Exercises

1. Add a `strlen_utf8` UDF returning the byte length of a string.
2. Add a `weighted_avg(value, weight)` UDAF with two state columns.
3. Register the UDF as `Volatile` and observe whether DataFusion evaluates it
   once or per-row.

## Next

Module 05 federates queries to PostgreSQL.
