# Unit 03 — DataFusion SQL & DataFrames

**Examples:** `df_hello`, `df_sql`, `df_dataframe`

Welcome to the query engine. `SessionContext` turns Arrow batches into
queryable tables; SQL and the DataFrame API both work on top of the same
planner.

## Lessons

### L1. First query
Run: `cargo run --bin df_hello`

- `SessionContext::new()` — the "connection" that holds catalogs & config.
- `ctx.register_batch("weather", batch)` — make a table from Arrow data.
- `ctx.sql("...").await?` parses, plans, and returns a `DataFrame`;
  `.collect().await?` executes and returns `Vec<RecordBatch>`.

### L2. Real SQL
Run: `cargo run --bin df_sql`

- `GROUP BY` + `SUM`/`COUNT` + aliases, `ORDER BY`, `LIMIT`.
- `JOIN` across two tables.
- `WHERE` and computed expressions (`amount / qty`).
- `pretty_format_batches` prints aligned tables for exploration.

### L3. The DataFrame API
Run: `cargo run --bin df_dataframe`

- Chainable, compile-checked: `.filter(...)`, `.select(...)`, `.sort(...)`,
  `.limit(...)` — all take `Expr`s built with `col()`, `lit()`, `.gt()`,
  arithmetic and `.alias()`.
- **Gotcha (v54):** `.filter`/`.select` return `Result`, so add `?`.
- `.logical_plan()` shows what the engine actually planned.

## The pipeline so far

```
SQL text / DataFrame calls
        │  parse + plan
        ▼
    LogicalPlan  ──optimize──►  optimized LogicalPlan
        │  execute
        ▼
  Vec<RecordBatch>  (Arrow data out)
```

## Practice

1. Register a `sales` table and write `SELECT region, AVG(amount)` grouping.
2. Recreate the same query with the DataFrame API and compare outputs.
3. Add a `JOIN` of two tables in both SQL and API form.