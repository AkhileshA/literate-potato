# Event, File, and Cloud Data Sources Labs

## Lab 1 — Kafka from producer to recovery

Create an `orders.v1` topic with several partitions. Produce events such as:

```json
{"event_id":"e-001","order_id":"o-100","version":1,"event_type":"PAID","event_time":"2026-08-19T10:00:00Z","amount":"15.50","currency":"USD"}
```

Use `order_id` as the key. Then send events for the same and different keys. Observe: same-key records retain partition order; unrelated keys can land in different partitions and have no global order.

### Consumer group drills

1. Start one consumer and record partitions/offsets.
2. Start a second member in the same group. Observe assignment/rebalance.
3. Stop one member. Observe reassignment.
4. Slow processing so lag grows. Distinguish current offset, committed offset, consumer lag, and end-to-end business freshness.
5. Crash after the external side effect but before offset commit. Observe duplicate delivery after restart.

**Rule:** offsets say where the consumer is; they do not prove an external database/API side effect succeeded. Use an idempotency key or transactional/staged sink.

## Lab 2 — Kafka retention, compaction, schema evolution

Use delete retention for replayable event history. Use compaction for a latest-state-by-key topic. A compaction tombstone represents deletion and needs careful consumer logic.

Schema evolution exercise:

1. Start with required `event_id`, `order_id`, `event_time`.
2. Add optional `merchant_id`; prove an old consumer still handles it.
3. Make a previously optional field required; show why rollout ordering/compatibility matters.
4. Add a source schema version and reject/route incompatible records rather than silently accepting them.

## Lab 3 — HDFS operations and failure model

HDFS write path: client asks NameNode for metadata/target DataNodes; client streams blocks through a replication pipeline; acknowledgements return through the pipeline. HDFS read path: client obtains block locations then reads from DataNodes, preferring nearby replicas when possible.

Practice these operations in a sandbox:

```text
hdfs dfs -mkdir -p /course/raw/orders
hdfs dfs -put orders.json /course/raw/orders/
hdfs dfs -ls -h /course/raw/orders
hdfs dfs -du -h /course/raw/orders
hdfs fsck /course/raw/orders -files -blocks -locations
```

### Drills

1. Change replication in a lab and inspect block placement.
2. Stop a DataNode; identify under-replication and recovery signals.
3. Enter NameNode safe mode only in a disposable environment; identify blocked writes.
4. Compare 10,000 tiny files with 10 large files containing the same data. Measure Spark startup/listing/tasks.

## Lab 4 — Azure Blob/ADLS design and access

Create only a sandbox account/container through the approved process. Use Entra/managed identity if available. Establish a desired prefix convention:

```text
raw/orders/source=checkout/ingest_date=2026-08-19/
validated/orders/event_date=2026-08-18/
curated/daily_revenue/event_date=2026-08-18/
```

This is an example, not a universal architecture. Every prefix needs an owner, schema, data classification, retention, reader/writer identity, and quality contract.

### Security and publication exercise

1. Grant a writer identity write access only to one test prefix/container.
2. Grant a reader identity read access only to curated output.
3. Prove allowed and denied operations. Record no credentials in screenshots/logs.
4. Write output to a run-scoped staging location.
5. Validate counts/schema.
6. Publish a clear complete version/manifest/table commit; never let readers unknowingly consume partial job output.

## Lab 5 — Parquet and lakehouse table behavior

Create a 50-column synthetic table and write CSV and Parquet. Query two columns with a filter. Compare size, scan bytes, time, and plan. Then sort/cluster data by a common filter and repeat.

Explain:

- **column projection:** read only required columns;
- **predicate pushdown:** pass a filter to data source where supported;
- **partition pruning:** skip directory/file partitions;
- **row-group pruning:** skip internal Parquet row groups using statistics;
- **compaction:** rewrite many small files into fewer appropriate files.

Next, use a table format approved for the lab. Demonstrate append, update/merge, delete, schema addition, snapshot/time-travel read, and a failed write. Document its metadata/commit behavior and retention policy. Never delete snapshots/checkpoints merely to save space without a recovery analysis.

## Lab 6 — Store choice by access pattern

For each workload create a one-page design:

| Workload | Must answer |
|---|---|
| money transfer | transaction boundary, ledger immutability, audit, duplicate handling |
| clickstream | event key, partitions, retention, lake layout, late data |
| cache | TTL, eviction, source of truth, stampede protection |
| text search | indexing source, reindex, mapping/version, reconciliation |
| IoT | partition key, time range, hot device/cardinality, retention |
| graph fraud | traversal depth, mutable relationships, alternative relational design |

Choose technology only after this page exists. “Because it is scalable” is not a design argument.

