# Module 07 — Kafka

## Run it

```bash
docker compose up -d                    # start Redpanda/Kafka on :9092
cargo run -p module-07-kafka -- --seed  # produce 100 JSON events
cargo run -p module-07-kafka            # query the topic
```

## What you learn

This is the flagship **custom source** module. We implement both
`TableProvider` and `ExecutionPlan` from scratch, turning a Kafka topic into a
queryable DataFusion table.

### The pieces

```
KafkaTable (TableProvider)
  └── scan(projection, filters, limit) -> KafkaExec (ExecutionPlan)
        └── execute(partition, ctx) -> SendableRecordBatchStream
              └── spawns a task: Kafka consumer -> parse JSON -> RecordBatch
```

### Key ideas

- **`scan` gets pushdown hints** — `projection` (which columns), `filters`,
  and `limit`. We honor projection (only build the columns the query wants) and
  clamp the message count by `limit`.
- **`RecordBatchReceiverStreamBuilder`** — the bridge between an async source
  (the Kafka consumer) and DataFusion's synchronous streaming pipeline. Spawn a
  producer task, send batches over a channel, and return `.build()` as the
  `SendableRecordBatchStream`.
- **One batch per `execute`** — for clarity we accumulate all consumed messages
  into a single batch; a production implementation would emit batches of ~8k
  rows continuously.

### JSON -> Arrow

Each Kafka message is a JSON object; we deserialize it with `serde` and pack
into Arrow arrays. This is the "last mile" of most streaming integrations.

## Exercises

1. Emit *multiple* batches (e.g. one per 16 messages) instead of one, and
   confirm the engine still sees the same total.
2. Add a `WHERE value > 50` query and implement `supports_filters_pushdown` to
   accept the filter, then evaluate it inside the consumer task.
3. Consume *multiple* partitions (parallelize the exec across partitions).

## Next

Module 08 does the same for Elasticsearch over its REST API.
