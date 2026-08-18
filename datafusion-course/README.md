# Apache DataFusion Course — Beginner to Advanced (Rust)

A hands-on, project-based course that teaches you to build SQL query engines and
federated data pipelines on top of **Apache DataFusion**. Every module is a
runnable Rust crate in a single Cargo workspace, with a lesson (`README.md`) and
exercises.

> **Pair with the [Apache Arrow course](../arrow-course)** — DataFusion stores
> and processes all data as Arrow `RecordBatch`es. The Arrow course (modules
> 01–08) covers the columnar memory model, compute kernels, IPC, Parquet, and
> Flight RPC that this course builds on.

## What you will build

You will learn DataFusion by wiring it up to *real* data sources:

| Module | Topic | Source |
|--------|-------|--------|
| 01 | Hello DataFusion | in-memory |
| 02 | File sources | CSV / JSON / Parquet / Avro |
| 03 | DataFrame API + SQL | local files |
| 04 | Custom functions | UDF / UDAF |
| 05 | **PostgreSQL** | `datafusion-table-providers` |
| 06 | **Azure Blob** | `object_store` + Azurite |
| 07 | **Kafka** | custom `TableProvider` + `rdkafka` |
| 08 | **Elasticsearch** | custom `TableProvider` + `reqwest` |
| 09 | **Oracle** | Arrow Flight SQL (23ai+) |
| 10 | Custom `TableProvider` | from scratch |
| 11 | Query optimization | custom optimizer rule |
| 12 | Production tuning | config, parallelism, memory |

## Prerequisites

- **Rust** (stable, ≥ 1.88). `rustup` is the recommended way to install it.
- **Docker** + Docker Compose (for PostgreSQL, Kafka, Elasticsearch, Azurite).
- **cmake** + a C toolchain (for `rdkafka`, builds `librdkafka` from source).
  - macOS: `brew install cmake`

## Getting started

```bash
# 1. Check the workspace compiles (downloads a lot of crates on first run)
cargo check --workspace

# 2. Run the first module
cargo run -p module-01-hello-datafusion

# 3. Start the external services used by modules 05–09
docker compose up -d

# 4. Run any module by name, e.g.:
cargo run -p module-05-postgres
cargo run -p module-07-kafka
```

## Module map

Each module has its own `README.md` with: concepts, the code walkthrough,
expected output, and exercises.

1. **01-hello-datafusion** — `SessionContext`, `DataFrame`, Arrow `RecordBatch`,
   and the query lifecycle (parse → plan → optimize → physical → execute).
2. **02-file-sources** — Reading/writing CSV, JSON, Parquet and Avro; listing
   tables and schema inference.
3. **03-dataframe-sql** — The DataFrame API, expressions, joins, aggregations,
   and `EXPLAIN`.
4. **04-udf-udaf** — Scalar and aggregate user-defined functions.
5. **05-postgres** — Federated queries over PostgreSQL using the community
   `datafusion-table-providers` crate.
6. **06-azure-blob** — Using Azure Blob Storage (via the Azurite emulator)
   through DataFusion's `object_store` integration.
7. **07-kafka** — Building a streaming-ish `TableProvider` over Kafka topics.
8. **08-elasticsearch** — A REST-backed `TableProvider` for Elasticsearch.
9. **09-oracle** — Querying Oracle 23ai via Arrow Flight SQL.
10. **10-custom-table-provider** — Implementing `TableProvider` +
    `ExecutionPlan` from scratch.
11. **11-query-optimization** — Logical/physical plans and writing a custom
    optimizer rule.
12. **12-production-tuning** — Batching, partitioning, memory pools, parallelism,
    and observability.

## External services

`docker-compose.yml` starts local stand-ins for everything but Oracle (which
needs a real instance — see module 09):

| Service | Port | Notes |
|---------|------|-------|
| Postgres | 5432 | seeded via `scripts/init-postgres.sql` |
| Azurite (Azure Blob emulator) | 10000 | dev storage account |
| Kafka + Zookeeper | 9092 | Redpanda/Kafka, topic auto-created |
| Elasticsearch | 9200 | single node, no auth |

## Troubleshooting

- **Long first build** — DataFusion pulls the Arrow stack; this is normal.
- **`rdkafka` fails to build** — install cmake (`brew install cmake`) and rerun.
- **Module 05–08 "connection refused"** — start `docker compose up -d` first.

## License

Educational material. Code is MIT/Apache-2.0; do whatever helps you learn.
