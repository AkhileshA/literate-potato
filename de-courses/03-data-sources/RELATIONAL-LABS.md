# Relational Data Sources: PostgreSQL and Oracle Labs

These labs teach database behavior through SQL and controlled failures. Run only in a personal/approved sandbox.

## Lab 1 — Schema is executable data quality

```sql
CREATE TABLE customer (
  customer_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  customer_key TEXT NOT NULL UNIQUE,
  email TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE customer_order (
  order_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  order_key TEXT NOT NULL UNIQUE,
  customer_id BIGINT NOT NULL REFERENCES customer(customer_id),
  amount NUMERIC(18,2) NOT NULL CHECK (amount >= 0),
  status TEXT NOT NULL CHECK (status IN ('CREATED', 'PAID', 'REFUNDED', 'CANCELLED')),
  event_time TIMESTAMPTZ NOT NULL,
  source_version BIGINT NOT NULL
);
```

**What this teaches:** a primary key identifies a row; a unique key identifies a business value; foreign keys stop orphan data; checks stop invalid values. These rules must be selected for business semantics, not used as arbitrary performance tools.

### Exercises

1. Attempt duplicate `order_key`, invalid status, negative amount, and unknown customer. Record database responses.
2. Add a refund table. Decide whether refund is a new event row, a mutable order status, or both; state the grain of every table.
3. Show why `FLOAT` is not appropriate for currency by comparing it with `NUMERIC`/Oracle `NUMBER`.

## Lab 2 — Transactions, MVCC, and deadlocks

Open two SQL sessions.

**Session A**

```sql
BEGIN;
UPDATE customer_order SET status = 'PAID' WHERE order_id = 1;
-- do not commit yet
```

**Session B**

```sql
SELECT status FROM customer_order WHERE order_id = 1;
UPDATE customer_order SET status = 'REFUNDED' WHERE order_id = 1;
```

Observe what reads see and which operation waits. Exact behavior depends on database/isolation configuration; record it rather than memorizing a generic answer.

### Deadlock drill

Session A updates row 1 then row 2; session B updates row 2 then row 1. One must be aborted to break the cycle. The fix is usually a consistent locking/update order plus short transactions—not unlimited retries.

### Concepts to explain

- **Atomicity:** all intended effects commit or none do.
- **Durability:** committed data survives a recoverable failure through redo/WAL logging.
- **MVCC/consistent read:** a reader may see a stable version while a writer changes a newer version.
- **Lock:** protects conflicting operations; lock waits are not necessarily bugs.
- **Deadlock:** a cycle of waits; database aborts a participant.

## Lab 3 — Query plans and indexes

Create enough synthetic data that a scan is measurable. In PostgreSQL use:

```sql
EXPLAIN (ANALYZE, BUFFERS)
SELECT order_id, amount
FROM customer_order
WHERE customer_id = 42
  AND event_time >= TIMESTAMPTZ '2026-08-01 00:00:00+00';
```

In Oracle use the approved plan/runtime tooling available in the sandbox. Do not rely only on a guessed explain plan; compare estimated cardinality with actual runtime evidence where possible.

Create and measure:

```sql
CREATE INDEX customer_order_customer_time_idx
  ON customer_order (customer_id, event_time DESC);
```

Column order matters: this supports a known customer plus time query. It may not serve a time-only broad scan efficiently. Every index increases write work and storage.

### Exercises

1. Compare exact primary-key lookup, customer history, one-month range, and `status='PAID'` returning 80% of rows.
2. Predict scan/index choice before running plans.
3. Insert/update a large batch before and after adding indexes; measure write impact.
4. Run table statistics collection/analysis and compare estimates.
5. Explain why a selective query with stale statistics can receive a poor plan.

## Lab 4 — PostgreSQL operational behavior

PostgreSQL updates/deletes leave old row versions that vacuum later cleans. Create a table, repeatedly update values, inspect table/statistics behavior, then learn how autovacuum prevents unbounded bloat. Do not disable it as a “performance fix.”

Practice a backup and restore to a brand-new lab database. Verify:

- table and index definitions;
- row counts;
- aggregate checksums/sums;
- permissions required by the restored application.

A backup is only a hypothesis until recovery is tested.

## Lab 5 — Oracle operational behavior

Map the terms:

| Term | Practical meaning |
|---|---|
| Instance | memory/processes serving a database |
| Tablespace/datafile | logical/physical storage structure |
| Redo | records committed change for recovery |
| Undo | supports rollback and consistent reads |
| SCN | change ordering/version mechanism |
| Segment/extent/block | table/index physical allocation hierarchy |
| RMAN | Oracle backup/recovery tooling |

In an authorized sandbox, create a schema, table, sequence/identity, indexes, and data. Ask the DBA which tablespaces, privileges, backup policy, partitioning features, and extraction mechanisms are sanctioned. Some Oracle features involve licensing or shared-system risk.

## Lab 6 — Safe Spark JDBC extraction

Start with a source-impact budget: maximum concurrent queries, permitted time window, read replica/snapshot availability, and allowed query shape.

```scala
val orders = spark.read.format("jdbc")
  .option("url", jdbcUrl)
  .option("dbtable", "(SELECT * FROM customer_order WHERE event_time >= ?) q")
  .option("user", user)
  .option("password", password)
  .load()
```

For production parameterize through secure, connector-supported configuration; never put credentials in source. For parallel range reads, test `partitionColumn`, `lowerBound`, `upperBound`, and a modest `numPartitions`. Monitor source CPU, I/O, lock waits, connections, query duration, and impact on OLTP traffic.

### Exercises

1. Extract once with one connection; establish baseline.
2. Extract with 4, then 16 parallel ranges. Record source impact; identify the point where more Spark tasks no longer help.
3. Show the null partition-column problem and design a separate query for nulls.
4. Explain why min/max bounds are used to divide work, not filter rows by themselves.

## Lab 7 — Incremental extract and CDC

Build an ingestion control table containing `source_name`, `last_successful_position`, `run_id`, `started_at`, `completed_at`, and status. Then model a failure between reading source changes and marking success.

The safe design needs:

1. a stable source position (log offset/SCN/LSN or carefully defined tuple high-water mark);
2. durable target writes;
3. target merge/deduplication keyed by business key and source version;
4. checkpoint update only after durable target success;
5. reconciliation against source.

Do not use only `updated_at > previous_time` without thinking about equal timestamps, time precision, commit order, late changes, updates, deletes, and retries.

