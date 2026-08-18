# Module 10 — Custom TableProvider from scratch

## Run it

```bash
cargo run -p module-10-custom-table-provider
```

## What you learn

This is the deep-dive: a complete `TableProvider` → `ExecutionPlan` pipeline
with no external source. Everything here is the *anatomy* you need for the real
sources (Kafka, Elasticsearch, Postgres, Oracle).

### The two traits

**`TableProvider`** — describes a table:

| Method | Role |
|--------|------|
| `schema()` | the columns and types |
| `table_type()` | `Base` / `View` / `Temporary` |
| `scan(state, projection, filters, limit)` | produce an `ExecutionPlan` |

**`ExecutionPlan`** — a *physical* query operator (a tree of nodes, each with
children, that produces `RecordBatch`es):

| Method | Role |
|--------|------|
| `name()` | short name for EXPLAIN |
| `properties()` | schema + partitioning + boundedness (`PlanProperties`) |
| `children()` / `with_new_children()` | the tree structure |
| `execute(partition, ctx)` | the actual work → `SendableRecordBatchStream` |

Plus `DisplayAs::fmt_as` so `EXPLAIN` prints something readable.

### PlanProperties

Every exec node carries:
- **schema** — what it produces
- **partitioning** — how data is split (`UnknownPartitioning(1)` = single partition)
- **emission_type** — `Incremental` (streaming) / `Final` / `Both`
- **boundedness** — `Bounded` (finite) vs `Unbounded` (streams forever)

### Pushdown hooks in `scan`

`scan` receives `projection`, `filters`, `limit`. We honor **limit pushdown**
(`n = limit.min(self.n)`) and **projection pushdown** (`project_schema`). For
filters, you'd override `supports_filters_pushdown` to accept them, then apply
them inside `execute`.

### How modules 07/08 reuse this

Replace `execute()`'s batch generation with:
- **Kafka**: consume messages → parse JSON → build batches.
- **Elasticsearch**: `POST _search` → parse hits → one batch.
- **Oracle**: Flight SQL `do_get` → `FlightRecordBatchStream`.

## Exercises

1. Add a second column `square = id * id` to `CounterTable` and confirm
   projection still works.
2. Implement `supports_filters_pushdown` to accept `id > k` and evaluate it
   inside `execute`.
3. Emit the batch stream lazily with a channel (`RecordBatchReceiverStreamBuilder`)
   instead of precomputing all batches.

## Next

Module 11 customizes the optimizer with a custom rule.
