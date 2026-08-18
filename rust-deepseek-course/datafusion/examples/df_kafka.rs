//! Unit 06 — Lesson 1: read JSON records from Kafka into DataFusion.
//!
//! > Run: `cargo run --bin df_kafka`   (needs Kafka on localhost:9092)
//!
//! The pipeline:
//!   Kafka topic (JSON messages)
//!     → `StreamConsumer` (rdkafka, async)
//!     → parse each message with `serde_json`
//!     → convert to Arrow columns (RecordBatch)
//!     → register as a DataFusion table → run SQL
//!
//! To keep the example self-contained it first *produces* a few JSON messages
//! into the topic, then consumes them back. Start Kafka with the
//! docker-compose.yml from the unit folder, or point BOOTSTRAP at your cluster.

use arrow::array::{ArrayRef, Float64Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use datafusion::prelude::*;
use futures::StreamExt;
use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::message::Message; // payload(), key(), offset() accessors
use rdkafka::producer::{BaseProducer, BaseRecord, Producer};
use serde::Deserialize;
use std::sync::Arc;
use std::time::Duration;

const BOOTSTRAP: &str = "localhost:9092";
const TOPIC: &str = "sensor-readings";

fn kf_err(e: rdkafka::error::KafkaError) -> datafusion::error::DataFusionError {
    datafusion::error::DataFusionError::Execution(e.to_string())
}

/// The JSON shape of one Kafka message. `serde` maps JSON keys → fields.
/// (`#[serde(rename_all = "camelCase")]` handles `deviceId`-style JSON keys.)
#[derive(Debug, Deserialize)]
struct SensorReading {
    device: String,
    temperature: f64,
    ts: String,
}

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    // 0) Seed the topic with sample JSON records (like a producer would).
    seed_topic().map_err(kf_err)?;
    println!("seeded {TOPIC} with sample records\n");

    // 1) Consume messages as a stream. `StreamConsumer` turns each partition
    //    into an async stream of `BorrowedMessage`s.
    let consumer: StreamConsumer = ClientConfig::new()
        .set("group.id", "df-course-group")
        .set("bootstrap.servers", BOOTSTRAP)
        .set("session.timeout.ms", "6000")
        .set("enable.partition.eof", "false")
        .set("auto.offset.reset", "earliest") // start at the beginning
        .create()
        .map_err(kf_err)?;

    consumer.subscribe(&[TOPIC]).map_err(kf_err)?;

    // 2) Read a few messages, decode JSON, keep the ones that parse.
    let mut readings: Vec<SensorReading> = Vec::new();
    let mut message_stream = consumer.stream();
    while let Some(borrowed) = message_stream.next().await {
        match borrowed {
            Ok(msg) => {
                if let Some(payload) = msg.payload() {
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
        if readings.len() >= 5 {
            break;
        }
    }

    // 3) JSON records → Arrow columns.
    let schema = Arc::new(Schema::new(vec![
        Field::new("device", DataType::Utf8, false),
        Field::new("temperature", DataType::Float64, false),
        Field::new("ts", DataType::Utf8, false),
    ]));
    let devices: StringArray = readings.iter().map(|r| Some(r.device.as_str())).collect();
    let temps: Float64Array = readings.iter().map(|r| r.temperature).collect();
    let tss: StringArray = readings.iter().map(|r| Some(r.ts.as_str())).collect();
    let batch = RecordBatch::try_new(
        schema,
        vec![Arc::new(devices) as ArrayRef, Arc::new(temps), Arc::new(tss)],
    )?;
    println!("\nconverted to Arrow:\n{}", pretty_batch(&batch)?);

    // 4) Register as a table and query it like any other.
    let ctx = SessionContext::new();
    ctx.register_batch("sensor_readings", batch)?;

    let df = ctx
        .sql("SELECT device, AVG(temperature) AS avg_temp, COUNT(*) AS n
              FROM sensor_readings
              GROUP BY device
              ORDER BY avg_temp DESC")
        .await?;
    println!("\nresult:\n{}", pretty(&df).await?);

    println!("\nProduction note: for continuous ingestion, implement a\n\
              TableProvider whose scan() consumes the Kafka stream, and/or\n\
              micro-batch: consume for N seconds, append batches, re-query.");
    Ok(())
}
/// Produce 5 sample JSON messages so the consumer has something to read.
fn seed_topic() -> rdkafka::error::KafkaResult<()> {
    let producer: BaseProducer = ClientConfig::new()
        .set("bootstrap.servers", BOOTSTRAP)
        .set("message.timeout.ms", "5000")
        .create()?;

    let samples = [
        r#"{"device":"sensor-1","temperature":21.4,"ts":"2026-08-07T10:00:00Z"}"#,
        r#"{"device":"sensor-2","temperature":19.8,"ts":"2026-08-07T10:00:01Z"}"#,
        r#"{"device":"sensor-1","temperature":22.1,"ts":"2026-08-07T10:00:05Z"}"#,
        r#"{"device":"sensor-3","temperature":24.0,"ts":"2026-08-07T10:00:06Z"}"#,
        r#"{"device":"sensor-2","temperature":20.3,"ts":"2026-08-07T10:00:10Z"}"#,
    ];
    for json in samples {
        // send() returns the record back on failure — ignore it for a demo.
        // (a key is included so the generic key type K can be inferred)
        let _ = producer.send(BaseRecord::to(TOPIC).payload(json).key("sensor"));
    }
    producer.flush(Duration::from_secs(5))?;
    Ok(())
}

async fn pretty(df: &datafusion::dataframe::DataFrame) -> datafusion::error::Result<String> {
    let batches = df.clone().collect().await?;
    Ok(arrow::util::pretty::pretty_format_batches(&batches)?.to_string())
}

fn pretty_batch(batch: &RecordBatch) -> arrow::error::Result<String> {
    Ok(arrow::util::pretty::pretty_format_batches(&[batch.clone()])?.to_string())
}