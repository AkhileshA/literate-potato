# Spark Structured Streaming Labs

## Lesson 1 — A stream is an unbounded table

Batch input has an end; streaming input continues. Structured Streaming runs your DataFrame logic repeatedly as micro-batches by default. The important question is not “is it streaming?” but “how does state, output, failure, and late data behave forever?”

```scala
val parsed = spark.readStream.format("kafka")
  .option("kafka.bootstrap.servers", brokers)
  .option("subscribe", "orders")
  .load()
  .selectExpr("CAST(key AS STRING) AS key", "CAST(value AS STRING) AS raw_json", "timestamp AS kafka_time")
```

Kafka `value` is bytes. Parse it with an explicit schema, retain topic/partition/offset for diagnostics, and quarantine malformed messages. Never assume a topic’s JSON stays valid forever.

## Lesson 2 — Checkpoints and recovery

```scala
val query = transformed.writeStream
  .option("checkpointLocation", checkpointPath)
  .outputMode("append")
  .format("parquet")
  .start(outputPath)
```

A checkpoint stores query progress/state. It is durable identity, not cache. Deleting it causes the query to lose recovery knowledge; reusing it for a different query can corrupt operational assumptions. Each deployed stream needs a stable, isolated checkpoint location and a retention/recovery policy.

### Drill

Write a stream to a lab sink. Stop it during processing, restart with the same checkpoint, then restart from a copied/new checkpoint. Record which input offsets and outputs occur in each case. Explain why sink idempotency still matters.

## Lesson 3 — Event time, windows, watermarks

```scala
val perMinute = events
  .withWatermark("event_time", "30 minutes")
  .groupBy(window(col("event_time"), "5 minutes"), col("merchant_id"))
  .agg(sum("amount").as("gross"))
```

Event time describes when something happened. Processing time describes when this job sees it. A 30-minute watermark tells Spark how long to retain state for event-time operations after progress has advanced; it does not mean late records cannot exist, and it does not recover lost records.

### Exercises

1. Send events for 10:00, then 10:40, then a late 10:05 event. Observe whether/when output changes under append/update modes.
2. Change watermark to 5 minutes and explain the state-versus-correction trade-off.
3. Choose a policy for an event later than your accepted lateness: drop with metric, quarantine, or correction pipeline.

## Lesson 4 — Stateful deduplication and state growth

Stateful deduplication remembers IDs. Without a time bound, memory/state grows forever.

```scala
val unique = events
  .withWatermark("event_time", "24 hours")
  .dropDuplicates("event_id")
```

The business must define how long a duplicate can reasonably arrive. An event ID duplicated after the state horizon can be processed again; idempotent downstream design remains valuable.

## Lesson 5 — Safe sink pattern with foreachBatch

```scala
val query = valid.writeStream
  .option("checkpointLocation", checkpointPath)
  .foreachBatch { (batch, batchId) =>
    // 1. validate batch counts/keys
    // 2. write to a staging area keyed by batchId
    // 3. execute an idempotent target merge using business key/version
    // 4. record successful batchId atomically with publication if possible
  }
  .start()
```

Micro-batches may replay. The sink must make re-execution safe: target merge by business key/version, unique constraint, or a transaction that records batch identity together with output. A “Kafka exactly once” claim does not automatically make arbitrary database/API side effects exactly once.

## Streaming capstone

Build Kafka → Spark → curated store payment metrics. Include key/schema design, validity/reject path, event-time metrics, duplicate handling, checkpoint, replay-safe sink, watermark policy, query-progress monitoring, lag dashboard, and a test that proves restart/duplicate behavior.

