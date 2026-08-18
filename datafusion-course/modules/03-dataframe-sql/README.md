# Module 03 — DataFrame API + SQL

## Run it

```bash
cargo run -p module-03-dataframe-sql
```

## What you learn

DataFusion is a **dual-interface** engine. SQL and the DataFrame API produce the
same logical plan tree. SQL is parsed (`sqlparser`); the DataFrame API builds the
plan directly with typed `Expr` values.

### The expression system

Everything is an `Expr`:

```rust
col("age").gt(lit(30_i64))                     // age > 30
col("a").and(col("b"))                          // a AND b
col("quantity").mul(col("unit_price"))          // quantity * unit_price
count(col("order_id"))                          // aggregate
col("revenue").sort(true, false)                // ORDER BY revenue DESC NULLS LAST
when(col("q").gt(lit(5)), lit("bulk")).otherwise(lit("small"))? // CASE
```

### Common DataFrame verbs

| Verb | SQL |
|------|-----|
| `df.select(vec![...])` / `select_columns(&[...])` | `SELECT` |
| `df.filter(expr)` | `WHERE` |
| `df.aggregate(group, aggs)` | `GROUP BY` |
| `df.sort(vec![...])` | `ORDER BY` |
| `df.limit(skip, Some(n))` | `LIMIT n OFFSET skip` |
| `df.join(right, JoinType::Inner, &["l"], &["r"], None)` | `JOIN ... ON` |

### Why use the DataFrame API over SQL?

- **Dynamic queries** — column lists and predicates are generated at runtime.
- **Type safety** — `lit(30_i64)` encodes the type at compile time.
- **Composability** — reuse and transform query fragments as Rust values.

Use SQL for one-off, human-written queries; use the API for programmatic ones.

### EXPLAIN

`df.explain(verbose, analyze)` prints the plan:

- `explain(false, false)` → logical plan only.
- `explain(true, false)` → logical + physical plans with details.
- `explain(false, true)` → `EXPLAIN ANALYZE`, runs the query and attaches
  per-operator timing and row counts.

Reading these plans is the single most important skill for the second half of
the course (modules 10–12).

## Exercises

1. Rewrite the window-function query using the DataFrame API and
   `Expr::over(Window)`.
2. Use `df.explain(false, true)` on the join query and find which physical join
   algorithm DataFusion chose (`HashJoin` vs `SortMergeJoin`) and why.
3. Build a query where the column names come from a `Vec<String>` at runtime.

## Next

Module 04 adds custom scalar and aggregate functions (UDF / UDAF).
