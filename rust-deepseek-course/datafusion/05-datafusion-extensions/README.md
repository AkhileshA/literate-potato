# Unit 05 — Extending DataFusion

**Examples:** `df_ext_table`, `df_ext_rule`

The final frontier: make **any datastore** queryable with SQL and teach the
optimizer new tricks. These are the two extension points most custom engines
build on.

## Lessons

### L1. Custom `TableProvider` + `ExecutionPlan`
Run: `cargo run --bin df_ext_table`

- `TableProvider` is what DataFusion sees: `schema()`, `table_type()`, and
  `scan(state, projection, filters, limit)`.
  - `projection` — only columns the query needs (**projection pushdown**).
  - `filters` / `limit` — can be applied inside the source if you support
    `supports_filters_pushdown` (**filter / limit pushdown**).
- `ExecutionPlan` is the physical operator: `execute()` returns a
  `SendableRecordBatchStream`. Our `StoreExec` turns a `HashMap` into batches.
- `PlanProperties` (schema, partitioning, boundedness) tells the scheduler how
  the operator behaves.
- Result: `SELECT ... FROM stocks WHERE price > 150 ORDER BY price` runs
  against our toy key/value store.

### L2. Custom `OptimizerRule`
Run: `cargo run --bin df_ext_rule`

- Optimizer rules rewrite `LogicalPlan`s into equivalent (ideally faster) plans.
- Modern `rewrite` API: `plan.map_expressions(...)` + `Expr::transform_up`,
  with `Transformed::yes/no` reporting changes.
- Our rule rewrites every `col = const` comparison into a custom UDF call —
  visible in the printed plan; note `<>` queries are untouched.

## Extension points summary

| Point | Trait / API | What you can do |
|-------|-------------|-----------------|
| New data source | `TableProvider` + `ExecutionPlan` | Query anything (DBs, APIs, custom files) |
| New functions | `ScalarUDFImpl`, `Accumulator` | Row-level and aggregate functions |
| Smarter plans | `OptimizerRule` | Rewrite plans before execution |
| New logical ops | custom `LogicalPlan` variants | Brand-new SQL semantics |

## Practice

1. Extend `CustomStore` to support **filter pushdown** (return `Exact` for
   `price > const` and filter inside `execute`).
2. Add a `limit` parameter to `StoreExec` and honor it.
3. Write a rule that rewrites `a AND a` into just `a` (see `Expr::BinaryExpr`).