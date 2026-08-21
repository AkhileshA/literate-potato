# L1 — Your first DataFusion query

**Example:** `cargo run --bin df_hello`

Time for the query engine. DataFusion's entry point is `SessionContext` — the
"database connection" that holds catalogs, tables, functions, and config.
You feed it Arrow batches, register them as tables, and query with SQL.

---

## 1. `SessionContext`: the entry point

```rust
use datafusion::prelude::*;

let ctx = SessionContext::new();
```

`SessionContext` is a cheap, thread-safe handle you clone freely. It is the
hub for everything in this course:

| Method | What it does |
|--------|--------------|
| `ctx.sql(sql)` | parse + plan + return a `DataFrame` |
| `ctx.table(name)` | a `DataFrame` for a registered table |
| `ctx.register_batch(name, batch)` | expose Arrow data as a table |
| `ctx.register_csv/parquet(name, path)` | expose files as tables |
| `ctx.register_udf/udaf` | add functions (unit 04) |

## 2. Registering Arrow data as a table

```rust
let batch = RecordBatch::try_new(schema.clone(), vec![/* columns */])?;
ctx.register_batch("weather", batch)?;
```

After this line, `weather` is a first-class table — the schema of the batch
*is* the table's schema. DataFusion never copies the data; it references the
batches and streams them at query time.

## 3. SQL in, batches out

```rust
let df = ctx.sql("SELECT * FROM weather").await?;
let results = df.collect().await?;
```

Two steps, both async:

1. `ctx.sql(...)` — **parses and plans** the SQL into an execution plan.
   Nothing runs yet.
2. `df.collect()` — **executes** and streams results back as
   `Vec<RecordBatch>` (results arrive in chunks, not one giant table).

Then you read columns the Arrow way you already know:

```rust
let batch = &results[0];
let cities = batch.column(0).as_any().downcast_ref::<StringArray>().unwrap();
let temps = batch.column(1).as_any().downcast_ref::<Float64Array>().unwrap();
for i in 0..batch.num_rows() {
    println!("{:<8} {:>5.1} C", cities.value(i), temps.value(i));
}
```

The whole engine (SQL parser → planner → optimizer → physical plan → Arrow
kernels) was between your `SELECT` and these two arrays. Your Arrow knowledge
from units 01–02 is exactly what you need to consume the output.

## 4. What just happened (the pipeline)

```
SQL text ──parse──► AST ──plan──► LogicalPlan ──optimize──► PhysicalPlan
                                                                    │ execute
                                                                    ▼
                                          Vec<RecordBatch> of Arrow columns
```

You'll see each stage in detail in unit 04 (expressions) and unit 05
(planner extension).

---

## Exercises

1. Register a second table `cities` with a `population` Int64 column and
   select it.
2. Change the SQL to `SELECT city FROM weather` and confirm only one column
   comes back (`batch.num_columns()`).
3. (Stretch) Print `df.logical_plan().display_indent()` for `SELECT * FROM
   weather` and identify the `TableScan` node.

### Solutions

1. Build a second `RecordBatch`, `ctx.register_batch("cities", batch)?`,
   then `ctx.sql("SELECT * FROM cities").await?`.
2. `results[0].num_columns()` will be `1` — projection happened before any
   data moved.
3. `println!("{}", df.logical_plan().display_indent());` shows a tree whose
   leaf is `TableScan: weather` — the plan DataFusion built for you.

## Checkpoint

- [ ] I can create a `SessionContext` and register a batch as a table
- [ ] I can run `ctx.sql(...)` and `collect()` results
- [ ] I can read result columns with `downcast_ref`
- [ ] I can describe the parse → plan → execute pipeline
