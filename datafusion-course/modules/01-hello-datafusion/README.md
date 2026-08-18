# Module 01 — Hello DataFusion

## Run it

```bash
cargo run -p module-01-hello-datafusion
```

## What you learn

Apache DataFusion is an **in-memory SQL query engine** built on **Apache Arrow**.
You don't run it as a standalone server (the way you run PostgreSQL or
ClickHouse). Instead, you **embed** it in your own Rust program and feed it data.

The mental model is a three-step loop:

```
register data sources  ->  write SQL (or DataFrame code)  ->  collect Arrow results
```

### Key concepts

| Concept | Role |
|---------|------|
| `SessionContext` | Your query "workspace". Holds registered tables, functions, object stores, and configuration. |
| `TableProvider` | A named source of data. `MemTable`, CSV/Parquet readers, and (later) Kafka/Postgres/Elasticsearch all implement this trait. |
| `RecordBatch` | A two-dimensional Arrow table (columnar, typed). The unit of data everywhere. |
| `DataFrame` | A *lazy* query plan. Nothing executes until you call `.collect()`. |

### The query lifecycle

When you call `ctx.sql("...")`:

1. **Parse** — SQL text → abstract syntax tree (using the `sqlparser` crate).
2. **Logical plan** — AST → `LogicalPlan` tree (e.g. `Filter(Scan(people))`).
3. **Optimize** — logical rewrites (predicate pushdown, constant folding...).
4. **Physical plan** — logical nodes become `ExecutionPlan`s (partitioned,
   parallel, CPU-bound).
5. **Execute** — the plan runs across threads producing `RecordBatch` streams.

You saw step 2 by printing `df.logical_plan()`. Module 11 goes deep on all of it.

### The two ways to query

```rust
// SQL (declarative)
let df = ctx.sql("SELECT name FROM people WHERE age >= 30").await?;

// DataFrame API (programmatic) — identical result
let df = ctx.table("people").await?
    .filter(col("age").gte(lit(30_i64)))?
    .select(vec![col("name")])?;
```

Both produce the same logical plan. Use whichever fits the task.

## Exercises

1. Change the SQL to aggregate: `SELECT count(*) AS n, avg(age) AS avg_age FROM people`.
2. Add a second `RecordBatch` partition to the `MemTable`
   (change `vec![vec![batch]]` to two batches) and confirm results are the same.
3. Print `df.clone().explain(false, false)?.show()` — read the logical and
   physical plans from top to bottom.

## Next

Module 02 replaces the hand-built `MemTable` with real files: CSV, JSON,
Parquet, and Avro.
