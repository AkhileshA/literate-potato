# Unit 06 — External Data Sources & Runtime Eval

**Examples:** `df_kafka`, `df_postgres`, `df_oracle`, `df_eval`

Connect DataFusion to the real world: JSON records from **Kafka**, tables from
**PostgreSQL** and **Oracle**, and a "Python-eval" pattern for applying
functions you only learn about at runtime.

All database examples follow the same shape:

```
External source ──query──► rows ──map──► Arrow columns ──register──► DataFrame ──SQL──► results
```

## Setup (one-time)

```bash
cd 06-external-data-sources
docker compose up -d        # Kafka + Postgres + Oracle, ~2 min first boot
docker compose ps           # wait until all three are "healthy"
```

Then run examples from `examples/`:

```bash
cargo run --bin df_kafka     # needs Kafka only
cargo run --bin df_postgres  # needs Postgres only
cargo run --bin df_oracle    # needs Oracle only (+ Oracle client libs, see L3)
cargo run --bin df_eval      # no services needed
```

## Lessons

### L1. Kafka: JSON records → Arrow → DataFrame
Run: `cargo run --bin df_kafka`

- `rdkafka` `StreamConsumer` turns partitions into an async stream of messages.
- `auto.offset.reset = earliest` replays from the beginning; `subscribe` joins
  the consumer group.
- JSON decoding with `serde`: `#[derive(Deserialize)]` maps keys → fields.
- The pipeline: message → `SensorReading` → three Arrow columns → one
  `RecordBatch` → `ctx.register_batch` → `GROUP BY` query.
- The example **produces** sample messages first, so it's self-contained.
- **Production note**: for continuous ingestion, implement a `TableProvider`
  whose `scan()` consumes the Kafka stream (see unit 05), or micro-batch:
  consume for N seconds, append batches, re-query.

### L2. PostgreSQL
Run: `cargo run --bin df_postgres`

- `tokio_postgres::connect(DSN)` → `(client, connection)`; the connection task
  must be `tokio::spawn`ed.
- `batch_execute` for DDL/seeding; `query` returns rows; `row.get::<T, _>(i)`
  is the typed accessor.
- Map rows → Arrow columns with iterator `collect()`, register, query.
- **Production note**: for query pushdown (filters/joins executed inside
  Postgres), see the `datafusion-postgres` crate — a `TableProvider` that lets
  DataFusion push predicates into Postgres.

### L3. Oracle
Run: `cargo run --bin df_oracle`

- The `oracle` crate is **synchronous** (talks ODPI-C); wrap it in
  `tokio::task::spawn_blocking` so it composes with async DataFusion.
- `query_as::<T>` maps rows directly into Rust tuples.
- Note: Oracle has no `CREATE TABLE IF NOT EXISTS` — the example drops/recreates.
- **macOS note**: Oracle needs its Instant Client libraries on the host
  (`brew install instantclient-basic` + ODPI-C env vars) even though the
  server runs in Docker. Linux usually finds them via `libclntsh.so`.

### L4. Runtime "eval" — functions you don't know at compile time
Run: `cargo run --bin df_eval`

This is the DataFusion answer to Python's `eval()`:

```rust
// SQL expression string arrives at runtime → parsed against df's schema
let expr = ctx.state().create_logical_expr("qty * price", df.schema())?;
df.clone().with_column("revenue", expr)?   // DataFrame in, DataFrame out
```

- **Expression eval**: any expression string over the DataFrame's columns —
  arithmetic, functions, casts. Bad input is a clean `Err`, not a crash.
- **Late-bound registry**: function bodies stored as strings, resolved only
  when a request names one (your "get the data at runtime" case).
- **Runtime UDF registration**: users name a function; you `register_udf` on
  the fly and reference it in later expressions.
- All paths return `Result<DataFrame>` — easy to chain in one engine.

Want more than expressions (loops, variables, real scripts)?
- **Rhai** (`rhai` crate): full scripting language embedded in Rust; register
  a Rhai closure as a DataFusion UDF for per-row logic.
- **PyO3**: actual Python `eval` — heavier, needs libpython.
- **WASM**: sandboxed compiled plugins via `wasmtime`, the most powerful
  (and most work).

## Comparison of the four patterns

| Lesson | Data shape | Direction | Key crates |
|--------|-----------|-----------|------------|
| L1 Kafka | stream of JSON | push (messages arrive) | `rdkafka`, `serde_json` |
| L2 Postgres | relational tables | pull (query) | `tokio-postgres` |
| L3 Oracle | relational tables | pull (query) | `oracle` |
| L4 eval | arbitrary expressions | in-place | `datafusion` only |

## Practice

1. Change the Kafka JSON schema (add a `humidity` field) and extend the
   `SensorReading` struct + Arrow conversion end-to-end.
2. Add a second Postgres table and `JOIN` it with `products` inside DataFusion.
3. In `df_eval`, add a registry entry whose body is a full `SELECT` with
   `WHERE`, and run it via `ctx.sql`.
4. Register a Rhai engine as a UDF that computes `sqrt` (docs: `rhai` crate).