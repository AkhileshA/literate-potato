//! Module 07 — Kafka as a streaming TableProvider
//!
//! We implement `TableProvider` + `ExecutionPlan` over a Kafka topic. The exec
//! spawns a consumer task, parses each JSON message into a row, batches them,
//! and pushes `RecordBatch`es through a channel into DataFusion's pipeline.
//!
//! Concepts covered:
//!   * `TableProvider::scan` returning a custom `ExecutionPlan`
//!   * `RecordBatchReceiverStreamBuilder` to feed an async source into the engine
//!   * projection pushdown (honoring the projection passed to `scan`)
//!   * seeding a topic (`--seed`)
//!
//! Prerequisites: `docker compose up -d` (starts Redpanda/Kafka on :9092).

use async_trait::async_trait;
use datafusion::arrow::array::{ArrayRef, Float64Array, Int64Array, StringArray};
use datafusion::arrow::datatypes::{DataType, Field, Schema, SchemaRef};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::Session;
use datafusion::datasource::{TableProvider, TableType};
use datafusion::error::Result;
use datafusion::logical_expr::Expr;
use datafusion::prelude::*;
use datafusion::execution::context::TaskContext;
use datafusion::physical_expr::EquivalenceProperties;
use datafusion::physical_plan::execution_plan::{Boundedness, EmissionType};
use datafusion::physical_plan::stream::RecordBatchReceiverStreamBuilder;
use datafusion::physical_plan::{
    DisplayAs, DisplayFormatType, ExecutionPlan, Partitioning, PlanProperties,
    SendableRecordBatchStream, project_schema,
};
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::producer::{FutureProducer, FutureRecord};
use rdkafka::{ClientConfig, Message};
use serde::Deserialize;
use std::fmt::{Debug, Formatter};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const TOPIC: &str = "events";
const BOOTSTRAP: &str = "localhost:9092";
const MAX_MESSAGES: usize = 100;

// One Kafka message = one JSON row.
#[derive(Debug, Deserialize)]
struct Event {
    id: i64,
    name: String,
    value: f64,
    region: String,
}

// --- The TableProvider --------------------------------------------------------

struct KafkaTable {
    schema: SchemaRef,
    bootstrap: String,
    topic: String,
    group: String,
    max_messages: usize,
}

impl Debug for KafkaTable {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "KafkaTable {{ topic: {} }}", self.topic)
    }
}

#[async_trait]
impl TableProvider for KafkaTable {
    fn schema(&self) -> SchemaRef {
        self.schema.clone()
    }

    fn table_type(&self) -> TableType {
        TableType::Base
    }

    async fn scan(
        &self,
        _state: &dyn Session,
        projection: Option<&Vec<usize>>,
        _filters: &[Expr],
        limit: Option<usize>,
    ) -> Result<Arc<dyn ExecutionPlan>> {
        // Projection pushdown: only the columns the query actually needs.
        let max = self.max_messages.min(limit.unwrap_or(self.max_messages));
        Ok(Arc::new(KafkaExec::new(
            projection,
            self.schema.clone(),
            self.bootstrap.clone(),
            self.topic.clone(),
            self.group.clone(),
            max,
        )))
    }
}

// --- The ExecutionPlan --------------------------------------------------------

#[derive(Debug, Clone)]
struct KafkaExec {
    projected_schema: SchemaRef,
    projection: Vec<usize>,
    bootstrap: String,
    topic: String,
    group: String,
    max_messages: usize,
    properties: Arc<PlanProperties>,
}

impl KafkaExec {
    fn new(
        projection: Option<&Vec<usize>>,
        schema: SchemaRef,
        bootstrap: String,
        topic: String,
        group: String,
        max_messages: usize,
    ) -> Self {
        let projected_schema = project_schema(&schema, projection).unwrap();
        let projection = projection
            .cloned()
            .unwrap_or_else(|| (0..schema.fields().len()).collect());
        let properties = Arc::new(PlanProperties::new(
            EquivalenceProperties::new(projected_schema.clone()),
            Partitioning::UnknownPartitioning(1),
            EmissionType::Incremental,
            Boundedness::Bounded,
        ));
        Self {
            projected_schema,
            projection,
            bootstrap,
            topic,
            group,
            max_messages,
            properties,
        }
    }
}

impl DisplayAs for KafkaExec {
    fn fmt_as(&self, _t: DisplayFormatType, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "KafkaExec: topic={} projection={:?}", self.topic, self.projection)
    }
}

impl ExecutionPlan for KafkaExec {
    fn name(&self) -> &'static str {
        "KafkaExec"
    }

    fn properties(&self) -> &Arc<PlanProperties> {
        &self.properties
    }

    fn children(&self) -> Vec<&Arc<dyn ExecutionPlan>> {
        vec![]
    }

    fn with_new_children(
        self: Arc<Self>,
        _: Vec<Arc<dyn ExecutionPlan>>,
    ) -> Result<Arc<dyn ExecutionPlan>> {
        Ok(self)
    }

    fn execute(
        &self,
        _partition: usize,
        _context: Arc<TaskContext>,
    ) -> Result<SendableRecordBatchStream> {
        let schema = self.projected_schema.clone();
        let schema_for_task = schema.clone();
        let projection = self.projection.clone();
        let bootstrap = self.bootstrap.clone();
        let topic = self.topic.clone();
        // Unique group per scan: every query re-reads the topic from the start
        // (real deployments use a shared group for incremental consumption).
        static SCAN_ID: AtomicUsize = AtomicUsize::new(0);
        let scan_id = SCAN_ID.fetch_add(1, Ordering::SeqCst);
        let group = format!("{}-{}-{}", self.group, std::process::id(), scan_id);
        let max_messages = self.max_messages;

        // Build a channel-backed stream; the consumer runs in a spawned task.
        let mut builder = RecordBatchReceiverStreamBuilder::new(schema, 16);
        let tx = builder.tx();

        builder.spawn(async move {
            let consumer: StreamConsumer = ClientConfig::new()
                .set("group.id", &group)
                .set("bootstrap.servers", &bootstrap)
                .set("auto.offset.reset", "earliest")
                .create()
                .map_err(|e| datafusion::error::DataFusionError::External(Box::new(e)))?;
            consumer
                .subscribe(&[&topic])
                .map_err(|e| datafusion::error::DataFusionError::External(Box::new(e)))?;

            let mut events: Vec<Event> = Vec::new();
            let mut seen = 0usize;
            while seen < max_messages {
                // Poll with a timeout so the loop ends even if the topic is empty.
                let msg = match tokio::time::timeout(Duration::from_secs(5), consumer.recv()).await {
                    Ok(Ok(m)) => m,
                    _ => break,
                };
                if let Some(payload) = msg.payload() {
                    if let Ok(ev) = serde_json::from_slice::<Event>(payload) {
                        events.push(ev);
                        seen += 1;
                    }
                }
            }

            // Emit one batch honoring the projection.
            let batch = make_batch(&events, &projection, &schema_for_task)?;
            tx.send(Ok(batch))
                .await
                .map_err(|e| datafusion::error::DataFusionError::Execution(e.to_string()))?;
            Ok(())
        });

        Ok(builder.build())
    }
}

// Build a projected RecordBatch from the parsed rows.
// Column order in the full schema: id(0), name(1), value(2), region(3).
fn make_batch(events: &[Event], projection: &[usize], schema: &SchemaRef) -> Result<RecordBatch> {
    let all: [ArrayRef; 4] = [
        Arc::new(Int64Array::from(events.iter().map(|e| e.id).collect::<Vec<_>>())),
        Arc::new(StringArray::from(events.iter().map(|e| e.name.clone()).collect::<Vec<_>>())),
        Arc::new(Float64Array::from(events.iter().map(|e| e.value).collect::<Vec<_>>())),
        Arc::new(StringArray::from(events.iter().map(|e| e.region.clone()).collect::<Vec<_>>())),
    ];
    let projected_cols: Vec<ArrayRef> = projection.iter().map(|&i| all[i].clone()).collect();
    Ok(RecordBatch::try_new(schema.clone(), projected_cols)?)
}

// --- Seeding -------------------------------------------------------------------

async fn seed() -> Result<()> {
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", BOOTSTRAP)
        .create()
        .map_err(|e| datafusion::error::DataFusionError::External(Box::new(e)))?;

    let regions = ["EMEA", "NA", "APAC"];
    for i in 0..MAX_MESSAGES {
        let ev = serde_json::json!({
            "id": i,
            "name": format!("user-{}", i % 7),
            "value": (i as f64) * 1.5 + 10.0,
            "region": regions[i % regions.len()],
        });
        producer
            .send(
                FutureRecord::to(TOPIC).key(&i.to_string()).payload(&ev.to_string()),
                Duration::from_secs(0),
            )
            .await
            .map_err(|(e, _)| datafusion::error::DataFusionError::External(Box::new(e)))?;
    }
    println!("seeded {MAX_MESSAGES} messages into '{TOPIC}'");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    if std::env::args().any(|a| a == "--seed") {
        return seed().await;
    }

    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int64, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("value", DataType::Float64, false),
        Field::new("region", DataType::Utf8, false),
    ]));

    let ctx = SessionContext::new();
    let table = KafkaTable {
        schema,
        bootstrap: BOOTSTRAP.to_string(),
        topic: TOPIC.to_string(),
        group: "datafusion-course".to_string(),
        max_messages: MAX_MESSAGES,
    };
    ctx.register_table("events", Arc::new(table))?;

    println!("=== events from Kafka ===");
    ctx.sql("SELECT * FROM events LIMIT 10").await?.show().await?;

    println!("\n=== aggregation (pushdown in EXPLAIN) ===");
    ctx.sql(
        "SELECT region, COUNT(*) AS n, SUM(value) AS total FROM events GROUP BY region ORDER BY total DESC",
    )
    .await?
    .show()
    .await?;

    Ok(())
}
