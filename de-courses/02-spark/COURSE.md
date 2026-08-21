# Apache Spark — Beginner to Advanced

This is a self-contained 10-week Spark course. It uses Scala/DataFrames because that is the most common productive path for JVM data-engineering teams. Learn the execution model before tuning knobs; a configuration value cannot repair an unknown bottleneck.

## Week 1 — What Spark is

Spark is a distributed computation engine. Your program has a **driver**, which builds the plan and coordinates work, and **executors**, which run tasks against partitions of data. A cluster manager (standalone, YARN, Kubernetes, or a managed service) allocates executor processes.

Core vocabulary:

| Term | Meaning |
|---|---|
| DataFrame | Distributed table with named columns and a schema |
| Partition | A chunk of a distributed dataset; usually one task processes one partition at a time |
| Transformation | Lazy description of work, such as `filter` or `join` |
| Action | Starts execution, such as `count`, `write`, or `collect` |
| Job | Work initiated by an action |
| Stage | A group of tasks separated from another group by a shuffle boundary |
| Task | One unit of work for one partition in a stage |
| Shuffle | Repartitioning data across executors, often for joins/aggregations |

```scala
val raw = spark.read.schema(orderSchema).json("/landing/orders")
val valid = raw.filter("order_id IS NOT NULL AND amount >= 0")
val counts = valid.groupBy("country").count()
counts.write.mode("overwrite").parquet("/curated/order_counts") // action
```

Nothing must run until the write. The aggregation needs records with the same country together, so expect a shuffle before it.

### Lab 1: predict execution

Create 1 million rows, then `filter`, `select`, `groupBy`, and `write`. Before running, draw jobs/stages and state where a shuffle occurs. Run `explain("formatted")` and compare with the Spark UI.

## Week 2 — Local setup and DataFrames

Start a local `SparkSession` and treat schemas as contracts. Schema inference is convenient for exploration but dangerous for production because empty files, malformed values, or changed samples may infer unexpected types.

```scala
import org.apache.spark.sql.types._
import org.apache.spark.sql.functions._

val orderSchema = StructType(Seq(
  StructField("order_id", StringType, nullable = false),
  StructField("customer_id", StringType, nullable = false),
  StructField("amount", DecimalType(18, 2), nullable = false),
  StructField("currency", StringType, nullable = false),
  StructField("event_time", TimestampType, nullable = false)
))

val orders = spark.read
  .schema(orderSchema)
  .option("mode", "PERMISSIVE")
  .json("/data/orders")

val daily = orders
  .filter(col("amount") >= lit(0))
  .withColumn("event_date", to_date(col("event_time")))
  .groupBy("event_date", "currency")
  .agg(sum("amount").as("revenue"), count(lit(1)).as("orders"))
```

Do not confuse a nullable schema field with a business rule. A source may legitimately contain a null but a curated table may reject it. Make validation explicit and persist quarantined records with reason codes.

### Exercises

1. Read malformed JSON with an explicit corrupt-record strategy; route invalid rows to a reject DataFrame.
2. Parse a string timestamp using an explicit format and UTC policy; prove the result around a daylight-saving boundary.
3. Write daily aggregates as Parquet and read only one selected column. Inspect the plan.

## Week 3 — SQL semantics in Spark

The DataFrame API builds SQL-like plans. Learn `select`, `where`, `when`, `coalesce`, `cast`, `groupBy`, `agg`, windows, joins, null semantics, and date/time functions before writing UDFs.

```scala
import org.apache.spark.sql.expressions.Window

val winner = Window
  .partitionBy("order_id")
  .orderBy(col("event_time").desc, col("ingestion_time").desc)

val latest = orders
  .withColumn("rank", row_number.over(winner))
  .where(col("rank") === 1)
  .drop("rank")
```

This is a deterministic deduplication rule only if the ordering columns fully break ties. If two versions have exactly equal values, add a source sequence or declared tie-breaker. Windowing requires grouping rows by key and normally causes an expensive exchange/sort.

### Null rules you must know

- `NULL = NULL` is not true; it is unknown.
- `where(col("x") =!= "A")` does not retain null values.
- Use `isNull`, `isNotNull`, `coalesce`, or null-safe equality (`<=>` in SQL) deliberately.
- `count("column")` excludes null; `count(lit(1))` counts rows.

### Lab 2: correctness first

Build an order fact from orders, payments, and refunds. Handle duplicate events, missing customer dimension rows, currency precision, late refunds, and nulls. Define your grain: “one current logical order” or “one order-version event”—not both.

## Week 4 — Partitions and files

There are three easy-to-confuse ideas:

1. **Input/output file layout:** physical files and directories in storage.
2. **Spark partitions:** units of task work in memory/execution.
3. **Table partitions:** layout columns, such as `event_date=2026-08-18`.

`repartition(n)` makes a full shuffle to create roughly `n` partitions. `coalesce(n)` reduces partitions with less movement but may create uneven tasks. Neither should be used blindly. `repartition(1)` creates a serial bottleneck and is unsuitable for normal production output.

```scala
val byDay = validated
  .repartition(col("event_date")) // only if this distribution is justified
  .write
  .mode("append")
  .partitionBy("event_date")
  .parquet("/curated/orders")
```

Choose storage partitions from common selective query predicates, not every available column. `customer_id` partitions usually create too many directories; `event_date` is common. Avoid a small-files epidemic: many tiny files increase listing, task scheduling, metadata, and open-call overhead.

### Lab 3: layout experiment

Write identical data in CSV, unpartitioned Parquet, date-partitioned Parquet, and excessively fine partitions. Query one day and one column. Record number of files, bytes read, tasks, time, and output size. State which layout you would deploy and why.

## Week 5 — Joins and shuffles

A join is where performance and correctness meet. First state relationship/cardinality and expected size:

- one-to-one: customer master keyed uniquely by customer ID;
- one-to-many: customer to orders;
- many-to-many: can multiply rows drastically.

Read the join plan. Common strategies:

- **Broadcast hash join:** copies a small side to executors; avoids shuffling the large side.
- **Sort-merge join:** shuffles/sorts both sides by key; common for large equi-joins.
- **Shuffled hash join:** possible for a build side that is manageable per partition.
- **Nested loop:** often a warning sign for non-equi joins or poor conditions.

```scala
val enriched = facts.join(broadcast(customers.select("customer_id", "segment")), Seq("customer_id"), "left")
```

Broadcast only after measuring actual serialized size and executor headroom. A compressed source file can become much larger in memory. Left join preserves fact rows; unmatched dimensions become null and should be measured.

### Skew

If one key (for example `UNKNOWN` or a large merchant) owns a disproportionate share, one or a few tasks run far longer, spill, or fail. Detect it from key counts and task duration/shuffle metrics. Fix the cause when possible—filter invalid keys, split workload, pre-aggregate—or salt only when the join/aggregation semantics permit it.

### Lab 4: join clinic

Create a 90%-hot key. Compare normal join, broadcast small dimension, and a suitable skew mitigation. Do not declare success until you compare correctness and task-duration distribution, not only average wall-clock time.

## Week 6 — Optimizer, plans, and adaptive execution

Spark SQL moves through unresolved/analyzed/optimized logical plans, then physical planning. Catalyst can push filters/projections, simplify expressions, reorder some operations, and select a join implementation. Adaptive Query Execution can alter some physical decisions after observing runtime shuffle statistics.

Use:

```scala
df.explain("formatted")
```

Read plans top-down and ask:

1. Did file scan push down selected columns and filters?
2. Where are `Exchange` nodes? They are shuffle boundaries.
3. Which join strategy was selected and what statistics informed it?
4. Are estimates wildly different from actual runtime rows?
5. Is a UDF blocking optimization?
6. Does the runtime UI show skew, spill, long GC, low parallelism, or sink wait?

Avoid magical configuration dumps. A measured change to shuffle partitions can help, but not if one hot key dominates or a database sink is saturated.

## Week 7 — Memory, cache, and failure patterns

Executors need memory for task execution, shuffle/sort/hash structures, cached data, and object overhead. When memory is insufficient, Spark can spill to disk; too much spill slows jobs. A larger heap may change garbage collection but cannot fix a huge Cartesian product.

Cache only when the same expensive DataFrame is reused across multiple actions and the storage level fits available memory. Always call `unpersist` when the reuse ends. Caching one-use data wastes memory and can evict more useful blocks.

Common symptoms:

| Symptom | Likely investigation |
|---|---|
| Driver OOM | `collect`, `toPandas`, huge metadata/plan, broadcast on driver |
| Executor OOM | skew, oversized partition, hash join/aggregation, object-heavy UDF |
| Fetch failure | lost executor/disk/network; check the root failure, not just retry |
| Long GC | allocation pressure, oversize heap, object-heavy code |
| Few slow tasks | skew, bad locality, straggler/sink behavior |
| Many tiny tasks | excess partitions/files and scheduler overhead |

### Lab 5: failure diagnosis

In a disposable environment create: a driver-collect failure, a skewed aggregation, and a small-file workload. For each capture the plan, UI evidence, root cause, smallest safe repair, and a regression test/alert.

## Week 8 — UDFs, RDDs, and external systems

Built-in functions are normally best because Spark understands their types and can optimize them. Scala UDFs are sometimes justified for domain logic that cannot be expressed otherwise, but they can block optimizer visibility and add row-level cost. RDD APIs are lower-level and useful for unusual unstructured work; do not choose them by default for tabular ETL.

Never open a JDBC/API connection for each row. Never make unbounded remote calls from tasks. Prefer supported connectors, bulk loads, staging tables, and `foreachPartition` with strict batching, rate limits, retries, and idempotency.

```scala
df.foreachPartition { rows =>
  // acquire a bounded, partition-scoped resource here
  // batch writes; close in finally; tolerate batch replay in sink design
}
```

This pattern is still dangerous without a defined retry and deduplication protocol. A task may run again after partial success.

## Week 9 — Testing and data quality

Test a DataFrame transformation with small, explicit fixtures. Normalize order before comparison when order is not contractual. Validate row counts, uniqueness, key coverage, null rules, accepted/rejected totals, numerical reconciliation, and schema.

```scala
val actual = transform(input).orderBy("order_id").collect().toSeq
assert(actual == expected)
```

Use real storage/database integration tests for writers and commit semantics. `local[*]` is useful but does not simulate distributed failures, networking, executor loss, or object-store behavior.

## Week 10 — Batch project

Create `daily-commerce-mart`.

Inputs: orders JSON, customer CSV, refunds JSON. Output: current-order table, daily revenue table, rejected-record dataset.

Required:

1. Explicit schemas and validation/quarantine reason codes.
2. Deterministic order deduplication.
3. Correct left join behavior and unmatched-customer metric.
4. Refund logic with a documented business rule.
5. Parquet layout justified by query pattern and measured file sizes.
6. `explain("formatted")` captured with interpretation.
7. A baseline and three measured performance experiments.
8. Replay-safe output strategy, tests, dashboard metrics, and runbook.

### Spark graduation test

Explain an action, job, stage, task, partition, narrow dependency, wide dependency, and shuffle. Given a plan/UI screenshot, identify the bottleneck before proposing a setting. Given a failed job, explain how you will preserve data correctness while recovering it.

