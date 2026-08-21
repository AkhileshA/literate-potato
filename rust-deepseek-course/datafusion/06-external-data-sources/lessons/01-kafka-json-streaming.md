# L1 — Kafka: JSON records → Arrow → DataFrame

**Example:** `cargo run --bin df_kafka` (needs Kafka on `localhost:9092`)

Connect DataFusion to a **stream**: JSON messages from Kafka, decoded with
`serde`, converted to Arrow columns, registered as a table, and queried with
SQL. The example is self-contained — it first *produces* sample messages,
then consumes them back.

---

## 1. Setup

Start Kafka from the unit folder (or point `BOOTSTRAP` at your cluster):

```bash
cd 06-external-data-sources
docker compose up -d
docker compose ps        # wait for kafka: healthy
```

## 2. The JSON shape, typed with serde

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct SensorReading {
    device: String,
    temperature: f64,
    ts: String,
}
```

`#[derive(Deserialize)]` maps JSON keys → fields by name
(`#[serde(rename_all = "camelCase")]` handles `deviceId`-style keys). A
`serde_json::from_str::<SensorReading>(&text)` gives you a typed record or a
clean error — bad messages are skipped, not fatal.

## 3. Consuming: `StreamConsumer` as an async stream

```rust
use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use futures::StreamExt;

let consumer: StreamConsumer = ClientConfig::new()
    .set("group.id", "df-course-group")
    .set("bootstrap.servers", BOOTSTRAP)
    .set("session.timeout.ms", "6000")
    .set("auto.offset.reset", "earliest")   // replay from the beginning
    .create()?;

consumer.subscribe(&[TOPIC])?;

let mut message_stream = consumer.stream();
while let Some(borrowed) = message_stream.next().await {
    match borrowed {
        Ok(msg) => {
            if let Some(payload) = msg.payload() {
                // payload is raw bytes → string → JSON → typed struct
                let text = String::from_utf8_lossy(payload);
                match serde_json::from_str::<SensorReading>(&text) {
                    Ok(r) => readings.push(r),
                    Err(e) => eprintln!("skipping bad JSON ({e}): {text}"),
                }
                println!("consumed offset {}: {text}", msg.offset());
            }
        }
        Err(e) => eprintln!("kafka error: {e}"),
    }
}
```

- `stream()` turns the consumer into an **async stream** of
  `BorrowedMessage`s — one `.next().await` per message.
- `auto.offset.reset = earliest` means new consumer groups start from the
  topic's beginning (great for demos and replays).
- `msg.offset()` / `msg.key()` / `msg.payload()` come from
  `rdkafka::message::Message`.

## 4. Records → Arrow columns

```rust
let devices: StringArray = readings.iter().map(|r| Some(r.device.as_str())).collect();
let temps: Float64Array  = readings.iter().map(|r| r.temperature).collect();
let tss: StringArray     = readings.iter().map(|r| Some(r.ts.as_str())).collect();

let batch = RecordBatch::try_new(schema, vec![Arc::new(devices) as ArrayRef, Arc::new(temps), Arc::new(tss)])?;
```

`Vec<SensorReading> → Vec<column arrays>` is a `map().collect()` per field —
exactly the builder-free pattern from unit 01.

## 5. Register + query

```rust
let ctx = SessionContext::new();
ctx.register_batch("sensor_readings", batch)?;

let df = ctx
    .sql("SELECT device, AVG(temperature) AS avg_temp, COUNT(*) AS n
          FROM sensor_readings
          GROUP BY device
          ORDER BY avg_temp DESC")
    .await?;
```

From here it's ordinary DataFusion — the Kafka part ended when the batch was
built.

The production shape (mentioned in the example): a `TableProvider` whose
`scan()` consumes the Kafka stream, or micro-batching — consume for N
seconds, append batches, re-query.

---

## Exercises

1. Add a `humidity` field to `SensorReading`, its JSON, the schema, and the
   query (`AVG(humidity)` per device).
2. Change `auto.offset.reset` to `latest` and run twice — explain why the
   second run sees fewer (or no) messages.
3. (Stretch) Skip the `seed_topic` call and produce messages from a second
   terminal while the consumer is running (`kafka-console-producer.sh`), to
   see live ingestion.

### Solutions

1. Three edits, one pattern: struct field + JSON string + schema field +
   column collect + SQL expression.
2. `latest` starts from the *current* end of the topic; the consumer group
   committed its offsets on run 1, so run 2 continues after them. `earliest`
   + a fresh group replays everything.
3. `docker compose exec kafka kafka-console-producer.sh --bootstrap-server
   localhost:9092 --topic sensor-readings` then paste JSON lines while the
   example runs.

## Checkpoint

- [ ] I can configure and subscribe an rdkafka `StreamConsumer`
- [ ] I can decode JSON messages with serde and skip bad ones
- [ ] I can map records to Arrow columns and register them as a table
- [ ] I understand `auto.offset.reset` and consumer-group offsets
