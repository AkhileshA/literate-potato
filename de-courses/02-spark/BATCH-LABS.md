# Spark Batch Labs: From First DataFrame to Production Job

Use a local Spark session first, then repeat the performance labs on a distributed sandbox. Every lab must produce a short report: input volume, schema, plan, metrics, result checks, failure behavior, and conclusion.

## Lab 1 — Build an explicit ingestion boundary

```scala
import org.apache.spark.sql.{DataFrame, SparkSession}
import org.apache.spark.sql.functions._
import org.apache.spark.sql.types._

val schema = StructType(Seq(
  StructField("event_id", StringType, true),
  StructField("order_id", StringType, true),
  StructField("amount", StringType, true),
  StructField("event_time", StringType, true),
  StructField("currency", StringType, true),
  StructField("_corrupt", StringType, true)
))

val raw = spark.read.schema(schema)
  .option("columnNameOfCorruptRecord", "_corrupt")
  .json(inputPath)

val typed = raw
  .withColumn("amount_decimal", col("amount").cast(DecimalType(18, 2)))
  .withColumn("event_ts", to_timestamp(col("event_time"), "yyyy-MM-dd'T'HH:mm:ssX"))
  .withColumn("currency_clean", upper(trim(col("currency"))))

val rejects = typed.where(
  col("_corrupt").isNotNull || col("event_id").isNull ||
  col("amount_decimal").isNull || col("amount_decimal") < 0 ||
  col("event_ts").isNull || !col("currency_clean").rlike("^[A-Z]{3}$")
)

val accepted = typed.exceptAll(rejects)
```

`exceptAll` is for a controlled lab; it can be expensive and duplicate-sensitive. In production, calculate a boolean `is_valid` and split with mutually exclusive filters. Preserve a reject reason, raw source location, ingest time, and source name.

### Exercises

1. Add `reject_reason` with separate cases for missing ID, bad amount, bad timestamp, and bad currency.
2. Decide whether a record with `amount = "1.234"` is invalid, rounded, or stored at higher precision. Add the test.
3. Prove `accepted.count + rejects.count == raw.count` for an input with duplicates. Explain why count itself is an action.

## Lab 2 — Understand lazy plans and actions

```scala
val transformed = accepted
  .select("event_id", "order_id", "amount_decimal", "event_ts", "currency_clean")
  .where(col("event_ts") >= lit("2026-08-01").cast("timestamp"))

transformed.explain("formatted")
val rows = transformed.count() // triggers a job
```

Write the answer before running:

- Does select require data movement? No; it is normally a narrow projection.
- Does filter require data movement? No; tasks can filter their own partitions.
- Does `groupBy(order_id)` require movement? Usually yes; equal keys must meet.
- Does `orderBy` require movement? Usually yes; global order requires exchange/range/sort.

### Task

Make a table with transformation, action, expected shuffle?, observed `Exchange` in plan?, observed stage count. Include `select`, `filter`, `withColumn`, `unionByName`, `distinct`, `groupBy`, `join`, `repartition`, `coalesce`, `orderBy`, `write`.

## Lab 3 — Exact deduplication with window functions

```scala
import org.apache.spark.sql.expressions.Window

val ordering = Window.partitionBy("event_id")
  .orderBy(col("source_version").desc, col("ingested_at").desc, col("source_file").desc)

val current = events
  .withColumn("row_num", row_number.over(ordering))
  .where(col("row_num") === 1)
  .drop("row_num")
```

The ordering columns are a business contract. If source version is not reliable, define a different rule. `dropDuplicates("event_id")` is shorter but may select an arbitrary representative if duplicate payloads differ.

### Exercises

1. Create duplicates with equal version but different ingest time and prove the winner.
2. Add a `payload_hash`; alert if the same ID/version has different payloads.
3. Compare a window dedupe with aggregate `max_by` where available. Inspect shuffle and correctness.

## Lab 4 — Joins: correctness, cardinality, strategy

Start by profiling each key.

```scala
val factKeys = facts.groupBy("customer_id").count()
val dimensionDuplicates = customers.groupBy("customer_id").count().where(col("count") > 1)
```

If the dimension has duplicate `customer_id`, a supposed many-to-one join becomes many-to-many and inflates money. Assert dimension uniqueness before joining.

```scala
val enriched = facts.join(
  broadcast(customers.select("customer_id", "segment")),
  Seq("customer_id"),
  "left"
)
```

### Lab process

1. Generate a large fact and a small unique dimension.
2. Run without a broadcast hint; record the physical plan.
3. Run with a broadcast hint only after computing dimension row count and approximate serialized size.
4. Create a duplicate dimension key. Show row inflation and add a quality gate.
5. Create a 90% hot fact key. Compare task durations; then choose a semantic-safe skew fix.

**Do not do:** blindly broadcast a table because it is “a dimension,” or use salting without proving all resulting duplicates/aggregations remain correct.

## Lab 5 — Files, partition pruning, and small files

```scala
val output = current
  .withColumn("event_date", to_date(col("event_ts")))
  .write
  .mode("overwrite")
  .partitionBy("event_date")
  .parquet(outputPath)

val oneDay = spark.read.parquet(outputPath)
  .where(col("event_date") === lit("2026-08-18"))
  .select("order_id", "amount_decimal")
oneDay.explain("formatted")
```

Read the scan node. Look for partition filters, pushed filters, and read schema. A partition filter avoids directory/file groups; Parquet column projection avoids unneeded columns; statistics can skip row groups. These optimizations are distinct.

### Experiments

Write the same data three ways: 1 file/partition, approximately sensible files, and hundreds of tiny files. Measure file count, job/task count, wall time, bytes read, and storage request count. Then write a compaction job and prove it preserved row/key/hash totals.

## Lab 6 — Performance diagnosis, not tuning folklore

Use this sequence every time:

1. State an invariant: e.g., every source event is accepted or rejected exactly once.
2. Record baseline input volume/distribution, cluster shape, runtime, cost, plan, and UI metrics.
3. Locate the largest cost: scan, shuffle, skew, spill, GC, scheduler, serial bottleneck, database/API sink, or output files.
4. Make one change.
5. Re-run the same workload; verify invariant and compare metrics.
6. Keep/revert and document why.

### Failure drills

| Drill | How to identify it | Likely repair direction |
|---|---|---|
| Driver OOM | driver log contains memory failure; plan/collect action | remove collection, aggregate/write distributed result |
| Few 30× slower tasks | task duration/shuffle skew | inspect hot keys, pre-aggregate/filter/salt safely |
| Huge shuffle spill | stage metrics show disk spill | reduce width, aggregate earlier, repartition sensibly, provision only after diagnosis |
| Many tiny task launches | many small input files/partitions | compact files, adjust partition strategy |
| Slow JDBC output | executor idle/wait, database sessions saturated | stage/bulk load/batch; lower bounded parallelism |
| Repeated work | multiple actions over same expensive lineage | persist only if reuse is real; unpersist after |

## Lab 7 — Testing a transformation

```scala
def currentOrders(input: DataFrame): DataFrame = {
  val window = Window.partitionBy("order_id").orderBy(col("version").desc)
  input.withColumn("rank", row_number.over(window))
    .where(col("rank") === 1).drop("rank")
}
```

Build a local test fixture containing no rows, one row, duplicates, equal versions, null key, negative amount, and two currencies. Compare output after `orderBy` because DataFrame order is not otherwise guaranteed. For money, compare decimals exactly; do not compare floating-point approximations unless that is intentional.

## Capstone — Batch commerce model

Implement source ingestion, validation, deterministic deduplication, customer enrichment, refund adjustment, daily output, quarantine, metrics, tests, and a replay-safe publication process. Submit these artifacts:

- a diagram of source → stages → outputs;
- input/output schemas and grain statement;
- plan/UI interpretation for the expensive stage;
- baseline and three controlled tuning experiments;
- validation/reconciliation query;
- failure and backfill runbook;
- known limitations and follow-up work.
