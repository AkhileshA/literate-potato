# Unit 04 — Expressions & User-Defined Functions

**Examples:** `df_expr`, `df_udf`, `df_aggr`

Everything in DataFusion is an **`Expr` tree**. Understand expressions and you
can extend the engine: scalar functions for row-level transforms, and
aggregate functions (via `Accumulator`) for group-level reductions.

## Lessons

### L1. Expr trees
Run: `cargo run --bin df_expr`

- `Expr` is a tree: `(price * 0.9) + 0.5` builds a nested structure you can
  inspect with `{:?}`.
- `col("price")`, `lit(...)`, arithmetic overloads, `.gt()`, `.alias()`.
- SQL text is just sugar: DataFusion parses it into the same `Expr` trees the
  API builds directly.

### L2. Scalar UDFs
Run: `cargo run --bin df_udf`

- `create_udf(name, input_types, return_type, volatility, impl)`.
- The impl receives `&[ColumnarValue]` (arrays **or** scalars) and returns a
  `ColumnarValue` — downcast to a concrete array to compute.
- `Volatility::Immutable` lets the optimizer constant-fold and reuse results.
- Register with `ctx.register_udf(...)` and call from SQL.

### L3. Aggregate UDFs (`Accumulator`)
Run: `cargo run --bin df_aggr`

- Aggregates reduce groups of rows; DataFusion updates your `Accumulator`
  batch-by-batch.
- `update_batch` (new data) → `state`/`merge_batch` (combine partials) →
  `evaluate` (final value).
- v54 note: `state()`/`evaluate()` use `ScalarValue`; the accumulator factory
  takes `AccumulatorArgs`.
- Our `mean_trimmed` drops min & max, then averages — compare with `AVG`.

## Practice

1. Write a UDF `meters_to_feet` (Float64 → Float64) and use it in a query.
2. Implement a `variance` UDAF with the same Accumulator pattern.
3. Build an `Expr` tree for `(a + b) * (c - d)` and print it with `{:?}`.