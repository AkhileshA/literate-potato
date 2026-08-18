# Module 12 — Production tuning

## Run it

```bash
cargo run -p module-12-production-tuning
```

## What you learn

Once your queries are correct, production is about **resource control** and
**observability**.

### The knobs

| Knob | Effect | Default |
|------|--------|---------|
| `datafusion.execution.target_partitions` | parallelism (cores) | CPU count |
| `datafusion.execution.batch_size` | rows per RecordBatch | 8192 |
| `datafusion.execution.parquet.enable_page_index` | finer pushdown | on |
| memory pool | cap/spill | `UnboundedMemoryPool` |

### Memory pools

- `GreedyMemoryPool(n)` — fail queries that exceed `n` bytes (good for
  multi-tenant: a runaway query fails instead of crashing the process).
- `FairSpillPool(n)` — spill to disk instead of failing.
- `UnboundedMemoryPool` (default) — no limit; fine for local/dev.

```rust
let runtime = RuntimeEnvBuilder::new()
    .with_memory_pool(Arc::new(GreedyMemoryPool::new(10 * 1024 * 1024)))
    .build_arc()?;
let ctx = SessionContext::new_with_config_rt(config, runtime);
```

### EXPLAIN ANALYZE

`df.explain(false, true)` runs the query and shows per-operator metrics: rows
emitted, elapsed time, bytes processed, spill counts. This is how you find the
slow operator.

### Observability

DataFusion integrates with `tracing` and `log`; operators expose `MetricsSet`s
via `ExecutionPlan::metrics()`. Production deployments typically scrape these
into Prometheus.

## Exercises

1. Run a query against a large Parquet file and compare `batch_size` 8192 vs
   65536 via `EXPLAIN ANALYZE` elapsed time.
2. Set a tiny `GreedyMemoryPool` (e.g. 1 MB) and watch a big aggregation fail —
   then raise it and compare.
3. Set `target_partitions` to 1 vs your CPU count and compare wall time on a
   CPU-bound query.

## Congratulations

You've completed the DataFusion course. You can now:
- run SQL and DataFrame queries over files (CSV/JSON/Parquet/Avro)
- federate queries across Postgres, Kafka, Elasticsearch, and Azure Blob
- query Oracle via Flight SQL
- write custom TableProviders, ExecutionPlans, and optimizer rules
- tune DataFusion for production

Combine with the [Arrow course](../../arrow-course) for the memory-model
foundation that underpins all of this.
