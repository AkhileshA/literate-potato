# Data Sources and Stores — Beginner to Advanced

This 12-week course teaches what each source is for, how it behaves, and how to integrate it safely with Spark. The key skill is choosing and operating a store based on its data-access pattern—not treating every system as a database or every database as a data lake.

## Unit 1 — A practical classification system

Ask these questions before choosing a source:

1. Is the data accessed by primary key, by ranges, by text search, by graph traversal, or by full scans/aggregations?
2. Does a multi-row/multi-table transaction have to be atomic?
3. How much latency, concurrency, write volume, and data volume are required?
4. Does the caller need strong consistency, or is eventual consistency acceptable?
5. Is the schema stable and relational, event-like, document-shaped, or sparse/wide?
6. Do we need replay, time travel, retention, governance, joins, and ad hoc analytics?
7. Who will operate it, recover it, secure it, and pay for it?

| Store family | Use it for | Do not choose it first for |
|---|---|---|
| Relational OLTP | transactional business records, constraints, point/range queries | cheap petabyte scans or unbounded event history |
| Kafka/event log | ordered partitioned events, decoupling, replay | arbitrary SQL queries and current relational state |
| HDFS/object storage | durable, low-cost analytical files | tiny random updates/low-latency lookups |
| Warehouse/lakehouse table | governed analytics, large scans, shared tables | high-frequency row-level OLTP transactions |
| Key-value/cache | fast key lookup, sessions, counters | authoritative relational history without deliberate durability design |
| Document | JSON aggregates with flexible shapes | joins and cross-document constraints |
| Wide-column | very high write rate keyed query patterns | arbitrary joins and unplanned query patterns |
| Search | keyword/full-text/relevance search | source of truth or exact financial totals |
| Graph | multi-hop relationship questions | ordinary reports and bulk scans |
| Time-series | metrics/time-window data/retention/downsampling | general-purpose transaction processing |

## Unit 2 — Relational database fundamentals

Relational systems store rows in tables and use SQL, constraints, indexes, transactions, and a query optimizer. Use them when the business needs authoritative state and rules such as “an order belongs to an existing customer” or “this payment ID can appear once.”

### Keys and constraints

- **Primary key:** unique, non-null row identity.
- **Foreign key:** ensures a referenced parent exists.
- **Unique constraint:** prevents duplicate business identifiers.
- **Check constraint:** enforces a predicate, such as amount ≥ 0.
- **Not null:** makes absence invalid.

Constraints are not merely application documentation. They protect data during bugs, ad hoc access, and concurrent writes.

### Transactions and isolation

A transaction groups changes. ACID is shorthand for atomicity, consistency, isolation, durability. Isolation has trade-offs: concurrent transactions can block or observe different snapshots depending on the database and isolation level. Learn lost updates, dirty reads, non-repeatable reads, phantom reads, lock waits, and deadlocks by reproducing them with two sessions.

### Indexes

An index speeds a specific access pattern but adds storage and write cost. A B-tree generally supports equality/range/order patterns; special indexes support text, JSON, spatial, or broad chronological cases. An index is not automatically useful: a query returning much of a table may be faster as a sequential scan.

**Practice:** create a 10 million-row orders table. Run exact ID lookup, customer-history query, month range query, and low-selectivity status query. For each, inspect the actual plan and explain whether an index helped.

## Unit 3 — PostgreSQL: how it works

PostgreSQL is a general relational database suited to OLTP, operational reporting, and moderate analytical workloads. It uses MVCC: updates/deletes create row versions so readers can generally work with a consistent snapshot while writers proceed. Old versions must be cleaned up by vacuum.

### Important internal concepts

- **WAL:** write-ahead log used for durability and recovery.
- **MVCC:** multiple row versions; visibility depends on transaction snapshot.
- **Vacuum/autovacuum:** reclaims/marks dead row versions and maintains health.
- **Statistics:** allow the optimizer to estimate row counts and choose plans.
- **Connection pool:** avoids overwhelming a process-per-connection server.
- **Replication/PITR:** availability/recovery mechanisms; test restore, not only backup creation.

### PostgreSQL lab sequence

1. Create customers/orders with primary, foreign, unique, and check constraints.
2. Insert/update/delete in two sessions. Observe snapshots and blocking.
3. Use `EXPLAIN (ANALYZE, BUFFERS)` on each query. Compare estimated and actual rows.
4. Create an index only after stating the query it supports. Measure write cost too.
5. Make many updates to produce dead tuples; investigate why autovacuum matters.
6. Create a deliberate deadlock by updating two rows in opposite order; resolve by using a stable order.
7. Export and restore a backup into a clean database; reconcile row counts and hashes.

### Spark ↔ PostgreSQL

Use JDBC for controlled batch access. Reading a table through one JDBC connection is simple but slow for large extracts. Partitioned reads can parallelize ranges, but every partition is another source query/connection; excessive parallelism hurts the production database.

```scala
val options = Map(
  "url" -> jdbcUrl,
  "dbtable" -> "public.orders",
  "user" -> user,
  "password" -> password,
  "partitionColumn" -> "order_id",
  "lowerBound" -> "1",
  "upperBound" -> "10000000",
  "numPartitions" -> "8",
  "fetchsize" -> "10000"
)
val orders = spark.read.format("jdbc").options(options).load()
```

Bounds divide ranges; they do not filter the table. Null keys need explicit handling. Obtain a consistent extraction strategy—snapshot/replica or a defined high-water mark—before parallelizing.

For writes, prefer staging tables plus a database-side merge/upsert, or a bulk loader where approved. Row-at-a-time executor writes are slow and can duplicate after retries.

## Unit 4 — Oracle: how it works

Oracle is an enterprise relational database with rich administrative, performance, recovery, and high-availability capabilities. Learn the concepts, then follow your DBA’s standards and license restrictions.

### Core model

- **Database:** physical files (datafiles, control files, redo logs).
- **Instance:** memory (SGA) and background/server processes that access the database.
- **Tablespace:** logical storage grouping; contains datafiles.
- **Redo/archived redo:** records change for recovery.
- **Undo:** preserves read consistency and supports rollback.
- **SCN:** ordering/version marker used in consistent reads/recovery contexts.
- **Schema/user:** namespace and principal; not just a folder.
- **Optimizer/statistics:** plans queries from known data distribution.

Oracle also has partitioning, materialized views, PL/SQL, multitenant databases, RAC, Data Guard, and RMAN. Know what these solve before using them: scale/availability/recovery/administration each carry operational cost.

### Oracle lab sequence

1. Create an authorized sandbox schema with least privilege.
2. Define tables, constraints, sequences/identity, and indexes.
3. Capture a plan for selective/non-selective predicates. Compare estimates with runtime behavior through approved tools.
4. Compare composite index orders for two query shapes.
5. Load a batch via JDBC; vary batch/fetch sizes and connection count while monitoring source impact.
6. Design incremental extraction handling updates and deletes. Explain why a plain `updated_at > last_run` predicate can miss data (clock precision, ties, commits, backdated change).
7. Discuss redo, undo, backup, and recovery requirements with a DBA; do not practice destructive recovery in shared environments.

## Unit 5 — CDC: getting changes from relational systems

There are four common patterns:

1. **High-water mark query:** easy but fragile around ties, updates, deletes, clocks, and transaction visibility.
2. **Audit/trigger table:** explicit history but adds source overhead and can be bypassed/mismanaged.
3. **Snapshot + diff:** simple conceptually but costly and not real time.
4. **Log-based CDC:** reads database change logs with transaction order; handles deletes well but requires platform setup, retention, schema/DDL handling, and monitoring.

CDC is an event feed, not automatically the final table. Consumers must handle duplicate delivery, out-of-order arrival across keys, schema evolution, tombstones/deletes, snapshot alignment, and replay.

**Lab:** Build a tiny source table and run insert/update/delete/rollback transactions. Simulate an extract crash before its checkpoint update. Demonstrate what duplicates or misses, then repair the design with a durable offset and idempotent target merge.

## Unit 6 — Kafka as a data source

Kafka stores durable event logs by topic partitions. Producers write records. Consumers read records and record their positions as offsets. Events with the same key go to the same partition and preserve order **within that partition**.

Key concepts:

- **Topic:** named stream.
- **Partition:** ordered log and unit of parallelism.
- **Offset:** position in a partition, not a global event ID.
- **Consumer group:** consumers sharing partitions; each partition is assigned to one active group member.
- **Retention:** age/size-based log retention.
- **Compaction:** retains latest record by key, with tombstones for deletion.
- **Replication:** copies partitions for fault tolerance.

### Kafka design lab

Model order events. Choose the key (usually order ID), define a versioned schema, select partitions from throughput/key distribution/consumer parallelism, and define retention. Run consumers, kill one mid-batch, then prove your sink survives duplicate delivery. Create a hot key and observe that additional consumers cannot split one partition’s work.

### Spark streaming ingestion

```scala
val events = spark.readStream
  .format("kafka")
  .option("kafka.bootstrap.servers", brokers)
  .option("subscribe", "orders")
  .load()
```

Kafka values are bytes. Parse and validate them; do not treat `value.cast("string")` as a schema. Checkpoint state stores processed offsets. A restarted stream may replay a batch, so end-to-end correctness depends on the sink as well as Kafka/Spark settings.

## Unit 7 — HDFS as a data source

HDFS is a distributed filesystem built for high-throughput batch processing on large files. A **NameNode** manages namespace and block metadata; **DataNodes** store blocks. The client asks the NameNode for locations, then reads/writes data directly to DataNodes. Replication and rack-aware placement tolerate hardware loss.

HDFS is not a general low-latency POSIX filesystem. Large sequential I/O is a strong fit; millions of tiny files burden NameNode metadata and Spark scheduling. A safe HDFS operator knows safe mode, `fsck`, quotas, permissions, snapshots, replication, balancing, and what NameNode high availability protects.

### HDFS lab

Upload 10 GB logical data once as many small files and once as compact files. Measure listing, job startup, task count, and scan performance. Stop a DataNode in a disposable cluster, observe under-replicated blocks, then document detection and recovery.

## Unit 8 — Azure Blob Storage and ADLS Gen2

Azure Blob Storage is cloud object storage. The basic hierarchy is storage account → container → blob. ADLS Gen2 adds a hierarchical namespace and file-system-oriented operations to Blob Storage. Compute is separated from storage: Spark workers may be far from data, so every list/read/write is a remote request subject to latency, credentials, throttling, and cost.

### Design rules

- Prefer managed identity/Entra ID and least-privilege roles/ACLs over account keys embedded in code.
- Use clear prefixes by dataset/purpose/date, not sensitive values.
- Plan lifecycle tiers/retention and account for capacity plus request/retrieval/network costs.
- Write compact columnar files; avoid rename/list-heavy algorithms and tiny files.
- Treat a successful upload as one part of publication. Readers should see a well-defined complete version, not an accidental partial output.

### ADLS lab

Create a lab container/file system. Prove both an allowed and denied access path using identity. Write partitioned Parquet through Spark, query one day, inspect requests/files, and calculate approximate cost. Expire a temporary credential in a safe lab and verify useful error handling without leaking tokens.

## Unit 9 — Files, Parquet, and table formats

CSV and JSON are flexible interchange formats but weak at type enforcement and expensive to scan. Parquet is columnar: it stores columns in chunks, enabling projection (read only selected columns) and predicate pruning using metadata/statistics. Write types deliberately—especially decimals, timestamps, and nested fields.

Plain Parquet files alone do not define safe multi-writer table transactions, snapshots, updates/deletes, or consistent schema evolution. Lakehouse table formats (Delta Lake, Iceberg, Hudi) add table metadata and commit protocols. Their implementations differ, but study these shared ideas: snapshots, optimistic concurrency, time travel, schema/partition evolution, merge/delete, compaction, retention, and catalog integration.

**Lab:** Write one plain Parquet dataset and one table-format dataset. Simulate concurrent or failed write conditions in a disposable environment. Compare how each exposes a consistent version, supports an update/delete, and recovers.

## Unit 10 — Warehouses, caches, documents, wide columns, search, graph, time series

### Warehouse

A warehouse optimizes analytical SQL through columnar storage, distributed execution, workload management, and separated/elastic compute in many products. Use it for BI and broad analytical queries. Model facts/dimensions, define metric semantics, avoid accidental high-cardinality joins, and govern cost/concurrency. It is often a serving layer, not a replacement for raw immutable history.

### Redis/key-value cache

Key-value stores retrieve by known key quickly. Use for cache-aside reads, session state, rate limits, counters, and ephemeral coordination. Define TTL, eviction, cache-miss behavior, invalidation, stampede control, and what remains the system of record when the cache disappears.

### Document database

Documents store aggregate-shaped JSON-like records. Good when a product reads/writes a whole aggregate with varying fields. Model access paths and indexes. Do not use a document schema to evade understanding relationships, uniqueness, transactions, or reporting needs.

### Wide-column stores (Cassandra/HBase style)

These prioritize high-scale, key-oriented reads/writes. Model tables from queries: partition key controls data placement; poor cardinality creates hot partitions; clustering columns define ordered retrieval within a partition. Cross-partition joins and unbounded scans are not their strength.

### Search index

Search engines build inverted indexes for token/relevance queries. They commonly ingest from a source of truth asynchronously. Design reindexing, index versioning, mapping changes, refresh delay, and reconciliation; never make a search index your only financial source of truth.

### Graph database

Graph stores make multi-hop relationship traversal natural: fraud rings, ownership, recommendations, dependencies. Use when multi-hop traversal is the core question, not because “relationships exist.”

### Time-series store

Designed around time, tags/dimensions, retention, rollups/downsampling, and time-window queries. Guard cardinality: user IDs or request IDs as tags/labels can create severe metadata costs.

## Unit 11 — Store-selection project

For each scenario choose one primary store and one integration pattern. Include schema/key design, consistency/durability, scaling bottleneck, security, recovery, and rejected alternatives.

1. Financial ledger and transfer workflow.
2. Web clickstream at high volume for hourly product analytics.
3. Operational customer profile with flexible attributes.
4. 10 ms session lookup with expiry.
5. Support-agent keyword search over tickets.
6. IoT readings queried by device and time range.
7. Fraud investigation requiring five-hop ownership paths.
8. Data lake for multi-year governed reporting with occasional corrections.

## Unit 12 — Advanced operations: details that prevent outages

### Kafka producer and consumer controls

The producer key chooses an ordering/partitioning domain. Acknowledgement settings control how much replication confirmation is required before a send is successful. Idempotent producer settings can prevent duplicate records caused by producer retries, but they do not deduplicate an application event created twice. Kafka transactions can atomically write records and consumer offsets within Kafka; an external database/API effect remains outside that boundary.

Consumer controls define operational behavior: maximum records per poll, poll interval, session timeout, fetch sizes, assignment strategy, offset commit mode, and retry/dead-letter handling. Tune from observed processing rate, partition count, batch duration, and freshness objective—not copied settings. A poison record needs bounded retry plus auditable quarantine; pausing a partition forever is an outage.

### HDFS availability and capacity

The NameNode contains namespace/block metadata and is a critical service; high availability uses active/standby design with shared edit-log/quorum mechanisms in typical deployments. DataNodes store replicas. Federation adds independent namespaces to scale metadata beyond a single namespace. Capacity must include raw data, replication or erasure-code overhead, shuffle/temporary output, growth, snapshots, and safety margin. Monitor NameNode metadata/heap, under-replicated blocks, failed volumes, full disks, quotas, and uneven utilization.

### Object store and lakehouse operations

Object storage has separate capacity, request, retrieval-tier, and network costs. Thousands of files can be expensive even when byte volume is small. Choose files/partitions from measured query predicates; compact only when read savings exceed rewrite cost and operational risk. Snapshots permit recovery only while metadata/data retention preserves them. Coordinate retention across raw files, table snapshots, checkpoints, Kafka topics, source backups, and compliance requirements.

### Database reliability review

For PostgreSQL/Oracle monitor connections, query latency, lock waits/deadlocks, I/O, replication/archival health, storage, backups, restore tests, and schema/statistics changes. For any source establish a source-impact budget. One data pipeline should never quietly starve the system that runs the business.

## Graduation test

You are ready to operate these sources when you can say, for any one pipeline: what is authoritative; the business key/grain; ordering/duplicate/deletion behavior; transaction/replay boundary; source impact; target idempotency; recovery procedure; storage layout; SLOs; and why a different store was not selected.
