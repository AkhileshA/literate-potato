//! Module 08 — Elasticsearch as a TableProvider
//!
//! We implement a `TableProvider` + `ExecutionPlan` that queries Elasticsearch's
//! REST API and packs the returned documents into a `RecordBatch`. ES is a
//! document store (not a row store), so the "table" is a flattened projection
//! of each hit's `_source`.
//!
//! Concepts covered:
//!   * a REST-backed TableProvider (fetch in `execute`)
//!   * `RecordBatchStreamAdapter` for a single async fetch
//!   * seeding an index (`--seed`)
//!
//! Prerequisites: `docker compose up -d` (starts Elasticsearch on :9200).

use async_trait::async_trait;
use datafusion::arrow::array::{ArrayRef, Float64Array, Int64Array, StringArray};
use datafusion::arrow::datatypes::{DataType, Field, Schema, SchemaRef};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::Session;
use datafusion::datasource::{TableProvider, TableType};
use datafusion::error::Result;
use datafusion::prelude::*;
use datafusion::logical_expr::Expr;
use datafusion::physical_expr::EquivalenceProperties;
use datafusion::physical_plan::execution_plan::{Boundedness, EmissionType};
use datafusion::physical_plan::stream::RecordBatchStreamAdapter;
use datafusion::physical_plan::{
    DisplayAs, DisplayFormatType, ExecutionPlan, Partitioning, PlanProperties,
    SendableRecordBatchStream, project_schema,
};
use std::fmt::{Debug, Formatter};
use std::sync::Arc;

const INDEX: &str = "products";
const ES_URL: &str = "http://127.0.0.1:9200";

// One Elasticsearch document in our demo index.
#[derive(Debug, serde::Deserialize, serde::Serialize)]
struct Product {
    id: i64,
    title: String,
    price: f64,
    category: String,
}

// --- The TableProvider --------------------------------------------------------

struct ElasticTable {
    schema: SchemaRef,
    url: String,
    index: String,
}

impl Debug for ElasticTable {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "ElasticTable {{ index: {} }}", self.index)
    }
}

#[async_trait]
impl TableProvider for ElasticTable {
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
        Ok(Arc::new(ElasticExec::new(
            projection,
            self.schema.clone(),
            self.url.clone(),
            self.index.clone(),
            limit.unwrap_or(100),
        )))
    }
}

// --- The ExecutionPlan --------------------------------------------------------

#[derive(Debug, Clone)]
struct ElasticExec {
    projected_schema: SchemaRef,
    projection: Vec<usize>,
    url: String,
    index: String,
    size: usize,
    properties: Arc<PlanProperties>,
}

impl ElasticExec {
    fn new(
        projection: Option<&Vec<usize>>,
        schema: SchemaRef,
        url: String,
        index: String,
        size: usize,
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
        Self { projected_schema, projection, url, index, size, properties }
    }
}

impl DisplayAs for ElasticExec {
    fn fmt_as(&self, _t: DisplayFormatType, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "ElasticExec: index={} projection={:?}", self.index, self.projection)
    }
}

impl ExecutionPlan for ElasticExec {
    fn name(&self) -> &'static str {
        "ElasticExec"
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
        _context: Arc<datafusion::execution::context::TaskContext>,
    ) -> Result<SendableRecordBatchStream> {
        let schema = self.projected_schema.clone();
        let projection = self.projection.clone();
        let url = format!("{}/{}/_search", self.url, self.index);
        let size = self.size;

        // A single async fetch wrapped in a stream of one batch.
        // (schema is cloned so the adapter and the async block each own one)
        let schema_for_stream = schema.clone();
        let fut = async move { query_es(&url, size, &projection, &schema).await };
        let stream = futures::stream::once(fut);
        Ok(Box::pin(RecordBatchStreamAdapter::new(schema_for_stream, stream)))
    }
}

async fn query_es(
    url: &str,
    size: usize,
    projection: &[usize],
    schema: &SchemaRef,
) -> Result<RecordBatch> {
    let body = serde_json::json!({
        "size": size,
        "query": { "match_all": {} }
    });
    let resp: serde_json::Value = reqwest::Client::new()
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| datafusion::error::DataFusionError::External(Box::new(e)))?
        .json()
        .await
        .map_err(|e| datafusion::error::DataFusionError::External(Box::new(e)))?;

    let products: Vec<Product> = resp["hits"]["hits"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|hit| serde_json::from_value(hit["_source"].clone()).ok())
        .collect();

    // Column order in the full schema: id(0), title(1), price(2), category(3).
    let all: [ArrayRef; 4] = [
        Arc::new(Int64Array::from(products.iter().map(|p| p.id).collect::<Vec<_>>())),
        Arc::new(StringArray::from(products.iter().map(|p| p.title.clone()).collect::<Vec<_>>())),
        Arc::new(Float64Array::from(products.iter().map(|p| p.price).collect::<Vec<_>>())),
        Arc::new(StringArray::from(products.iter().map(|p| p.category.clone()).collect::<Vec<_>>())),
    ];
    let cols: Vec<ArrayRef> = projection.iter().map(|&i| all[i].clone()).collect();
    Ok(RecordBatch::try_new(schema.clone(), cols)?)
}

// --- Seeding -------------------------------------------------------------------

async fn seed() -> Result<()> {
    let client = reqwest::Client::new();
    let samples = [
        Product { id: 1, title: "Keyboard".into(), price: 79.99, category: "peripherals".into() },
        Product { id: 2, title: "Mouse".into(), price: 49.99, category: "peripherals".into() },
        Product { id: 3, title: "Monitor".into(), price: 299.99, category: "displays".into() },
        Product { id: 4, title: "Laptop".into(), price: 1299.99, category: "computers".into() },
        Product { id: 5, title: "Headphones".into(), price: 199.99, category: "audio".into() },
    ];
    for p in &samples {
        client
            .put(format!("{ES_URL}/{INDEX}/_doc/{}", p.id))
            .json(p)
            .send()
            .await
            .map_err(|e| datafusion::error::DataFusionError::External(Box::new(e)))?;
    }
    println!("seeded {} products into '{INDEX}'", samples.len());
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    if std::env::args().any(|a| a == "--seed") {
        return seed().await;
    }

    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int64, false),
        Field::new("title", DataType::Utf8, false),
        Field::new("price", DataType::Float64, false),
        Field::new("category", DataType::Utf8, false),
    ]));

    let ctx = SessionContext::new();
    let table = ElasticTable {
        schema,
        url: ES_URL.to_string(),
        index: INDEX.to_string(),
    };
    ctx.register_table("products", Arc::new(table))?;

    println!("=== products from Elasticsearch ===");
    ctx.sql("SELECT * FROM products").await?.show().await?;

    println!("\n=== aggregation ===");
    ctx.sql(
        "SELECT category, COUNT(*) AS n, AVG(price) AS avg_price FROM products GROUP BY category ORDER BY avg_price DESC",
    )
    .await?
    .show()
    .await?;

    Ok(())
}
