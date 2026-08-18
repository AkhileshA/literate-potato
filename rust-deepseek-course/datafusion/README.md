# Apache Arrow & DataFusion Track

Learn in-memory **columnar analytics** with Apache Arrow and then build on top of
it with **DataFusion**, a fast, extensible, SQL-powered query engine written in
Rust. Designed for the building blocks of real data systems.

**Prerequisite:** the [Rust language track](../rust/README.md) up through unit 03
(collections, traits, iterators). You do NOT need the advanced Rust units first.

## Units

| Unit | Topic | What you will learn | Examples |
|------|-------|---------------------|----------|
| [01-arrow-foundations](01-arrow-foundations) | Arrow basics | `Array`, `DataType`, `Field`, `RecordBatch`, builders, `Schema`, zero-copy slices, casting | `arrow_hello`, `arrow_builders`, `arrow_schema` |
| [02-arrow-compute-io](02-arrow-compute-io) | Compute & IO | Compute kernels (`add`, `filter`…), `Table`/`ListArray`, IPC, Parquet, CSV | `arrow_compute`, `arrow_ipc`, `arrow_parquet` |
| [03-datafusion-sql](03-datafusion-sql) | Query engine | `SessionContext`, SQL basics, `DataFrame` API, projections/filters/joins/aggregation, UDFs | `df_hello`, `df_sql`, `df_dataframe` |
| [04-datafusion-expressions](04-datafusion-expressions) | Expression API | `Expr` trees, scalar UDFs, `SessionState`, custom functions, `Accumulator` for aggregates, window & array functions | `df_expr`, `df_udf`, `df_aggr` |
| [05-datafusion-extensions](05-datafusion-extensions) | Extending DataFusion | Custom `TableProvider`, `TableFunction`, logical & physical optimization rules | `df_ext_table`, `df_ext_rule` |
| [06-external-data-sources](06-external-data-sources) | Real data sources | Kafka + JSON streaming, PostgreSQL, Oracle, runtime "eval" of expressions over a DataFrame | `df_kafka`, `df_postgres`, `df_oracle`, `df_eval` |

## The mental model

```
SQL / DataFrame API
        │
        ▼
   LogicalPlan (typed Expr trees)      ← unit 04
        │  planned + optimized
        ▼
   PhysicalPlan (executors)
        │  → arrow RecordBatch columns  ← units 01–02 compute kernels
        ▼
   Output rows you can inspect
```

- **Arrow** is your *data format* (columns of typed values, zero-copy slicing).
- **DataFusion** is your *query engine*: SQL/API → logical plan → physical plan
  → batches of Arrow data.

## Getting started

```bash
cd examples
# Arrow first
cargo run --bin arrow_hello
# Then DataFusion
cargo run --bin df_hello
```

Full builds of the Arrow/DataFusion dependencies take a **few minutes the first
time** — that is normal. Subsequent builds are incremental and fast.

## Useful reference docs

Open these while reading lessons (links inside lessons, but bookmarked here):

- Arrow Rust docs: <https://docs.rs/arrow>
- Arrow compute kernel list: <https://docs.rs/arrow/latest/arrow/compute/index.html>
- DataFusion docs: <https://docs.rs/datafusion>
- DataFusion user guide: <https://datafusion.apache.org/>

## External data sources (unit 06)

The Kafka/Postgres/Oracle examples need local services:

```bash
cd 06-external-data-sources
docker compose up -d
```

Unit 06 also contains `df_eval`, the "Python-eval" pattern for applying
runtime-provided expressions to a DataFrame — no services required.