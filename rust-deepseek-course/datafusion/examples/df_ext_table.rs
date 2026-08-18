//! Unit 05 — Lesson 1: a custom `TableProvider` + `ExecutionPlan`.
//!
//! > Run: `cargo run --bin df_ext_table`
//!
//! This is the heart of extending DataFusion: make any datastore queryable.
//! We implement
//!   1. `TableProvider` — the table DataFusion sees (schema + how to scan it)
//!   2. `ExecutionPlan`  — the physical operator that actually emits batches
//!
//! Modeled on DataFusion's own `custom_datasource` example.

use async_trait::async_trait;
use datafusion::arrow::array::{Float64Builder, StringBuilder};
use datafusion::arrow::datatypes::{DataType, Field, Schema, SchemaRef};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::Session;
use datafusion::common::Result;
use datafusion::datasource::{TableProvider, TableType};
use datafusion::execution::context::TaskContext;
use datafusion::logical_expr::Expr;
use datafusion::physical_expr::EquivalenceProperties;
use datafusion::physical_plan::execution_plan::{Boundedness, EmissionType};
use datafusion::physical_plan::memory::MemoryStream;
use datafusion::physical_plan::{
    DisplayAs, DisplayFormatType, ExecutionPlan, Partitioning, PlanProperties,
    SendableRecordBatchStream, project_schema,
};
use datafusion::prelude::*;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() -> Result<()> {
    // --- our "datastore": a key/value store with typed rows ------------------
    let store = CustomStore::new();
    store.insert("aapl", 182.5);
    store.insert("goog", 141.0);
    store.insert("msft", 415.2);

    let ctx = SessionContext::new();
    ctx.register_table("stocks", Arc::new(store))?;

    // Query it with ordinary SQL!
    let df = ctx
        .sql("SELECT ticker, price FROM stocks WHERE price > 150 ORDER BY price DESC")
        .await?;

    // Show the plan, including our CustomExec node.
    println!("logical plan:\n{}\n", df.logical_plan().display_indent());
    println!("{}", pretty(&df).await?);

    Ok(())
}

/// ---------------------------------------------------------------------------
/// 1) TableProvider: describes the table to the planner.
/// ---------------------------------------------------------------------------
#[derive(Debug)]
struct CustomStore {
    data: Arc<Mutex<HashMap<String, f64>>>, // ticker -> price
}

impl CustomStore {
    fn new() -> Self {
        Self { data: Arc::new(Mutex::new(HashMap::new())) }
    }
    fn insert(&self, ticker: &str, price: f64) {
        self.data.lock().unwrap().insert(ticker.to_string(), price);
    }
    fn schema() -> SchemaRef {
        SchemaRef::new(Schema::new(vec![
            Field::new("ticker", DataType::Utf8, false),
            Field::new("price", DataType::Float64, false),
        ]))
    }
}

#[async_trait]
impl TableProvider for CustomStore {
    fn schema(&self) -> SchemaRef {
        Self::schema()
    }

    fn table_type(&self) -> TableType {
        TableType::Base
    }

    /// DataFusion calls this to plan a scan; we return an ExecutionPlan that
    /// knows how to stream our rows as Arrow batches.
    async fn scan(
        &self,
        _state: &dyn Session,
        projection: Option<&Vec<usize>>,
        _filters: &[Expr],   // could apply filter pushdown here
        _limit: Option<usize>, // ...and limit pushdown
    ) -> Result<Arc<dyn ExecutionPlan>> {
        Ok(Arc::new(StoreExec::new(
            projection,
            self.schema(),
            Arc::new(StoreReader {
                data: Arc::clone(&self.data),
            }),
        )))
    }
}

/// ---------------------------------------------------------------------------
/// 2) ExecutionPlan: the physical operator that emits RecordBatches.
/// ---------------------------------------------------------------------------
#[derive(Debug)]
struct StoreReader {
    data: Arc<Mutex<HashMap<String, f64>>>,
}

#[derive(Debug)]
struct StoreExec {
    reader: Arc<StoreReader>,
    projection: Option<Vec<usize>>,
    projected_schema: SchemaRef,
    cache: Arc<PlanProperties>,
}

impl StoreExec {
    fn new(
        projection: Option<&Vec<usize>>,
        schema: SchemaRef,
        reader: Arc<StoreReader>,
    ) -> Self {
        let projected_schema = project_schema(&schema, projection).unwrap();
        let cache = Arc::new(PlanProperties::new(
            EquivalenceProperties::new(projected_schema.clone()),
            Partitioning::UnknownPartitioning(1),
            EmissionType::Incremental,
            Boundedness::Bounded,
        ));
        Self { reader, projection: projection.cloned(), projected_schema, cache }
    }
}

impl DisplayAs for StoreExec {
    fn fmt_as(&self, _t: DisplayFormatType, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "StoreExec")
    }
}

impl ExecutionPlan for StoreExec {
    fn name(&self) -> &'static str {
        "StoreExec"
    }

    fn properties(&self) -> &Arc<PlanProperties> {
        &self.cache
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
        // Read the "store" into Arrow columns.
        let snapshot: Vec<(String, f64)> = self
            .reader
            .data
            .lock()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();

        let mut tickers = StringBuilder::new();
        let mut prices = Float64Builder::new();
        for (t, p) in &snapshot {
            tickers.append_value(t);
            prices.append_value(*p);
        }

        // Build the *full* batch, then project down to the requested columns.
        let full = RecordBatch::try_new(
            Self::schema(),
            vec![Arc::new(tickers.finish()), Arc::new(prices.finish())],
        )?;
        let batch = match &self.projection {
            Some(ix) => full.project(ix)?,
            None => full,
        };

        Ok(Box::pin(MemoryStream::try_new(
            vec![batch],
            self.projected_schema.clone(),
            None,
        )?))
    }
}

/// Convenience impl so StoreExec can ask for the schema.
impl StoreExec {
    fn schema() -> SchemaRef {
        CustomStore::schema()
    }
}

async fn pretty(df: &datafusion::dataframe::DataFrame) -> Result<String> {
    let batches = df.clone().collect().await?;
    Ok(arrow::util::pretty::pretty_format_batches(&batches)?.to_string())
}