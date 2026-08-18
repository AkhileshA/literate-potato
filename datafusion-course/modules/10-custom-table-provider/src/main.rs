//! Module 10 — A custom TableProvider from scratch
//!
//! This is the heart of the course. We implement the full
//! `TableProvider` -> `ExecutionPlan` pipeline for a synthetic `CounterTable`
//! that produces the integers `0..n`. No network, no files — just the pure
//! interface anatomy, so you can see every moving part.
//!
//! Concepts covered:
//!   * `TableProvider`: `schema`, `table_type`, `as_any`, `scan`
//!   * `ExecutionPlan`: `name`, `properties`, `children`, `with_new_children`, `execute`
//!   * `DisplayAs` (for EXPLAIN output)
//!   * projection pushdown, limit pushdown
//!
//! After this, modules 07 (Kafka) and 08 (Elasticsearch) read as the same code
//! with a real `execute()`.

use async_trait::async_trait;
use datafusion::arrow::array::{ArrayRef, Int64Array};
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
use datafusion::execution::context::TaskContext;
use std::fmt::{Debug, Formatter};
use std::sync::Arc;

// --- The TableProvider ---------------------------------------------------------

/// A table with a single column `id` producing values `0..n`.
struct CounterTable {
    schema: SchemaRef,
    n: usize,
    batch_size: usize,
}

impl Debug for CounterTable {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "CounterTable {{ n: {} }}", self.n)
    }
}

#[async_trait]
impl TableProvider for CounterTable {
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
        // Limit pushdown: don't generate more rows than the query asks for.
        let n = limit.map_or(self.n, |l| l.min(self.n));
        Ok(Arc::new(CounterExec::new(projection, self.schema.clone(), n, self.batch_size)))
    }
}

// --- The ExecutionPlan ---------------------------------------------------------

#[derive(Debug, Clone)]
struct CounterExec {
    projected_schema: SchemaRef,
    n: usize,
    batch_size: usize,
    properties: Arc<PlanProperties>,
}

impl CounterExec {
    fn new(
        projection: Option<&Vec<usize>>,
        schema: SchemaRef,
        n: usize,
        batch_size: usize,
    ) -> Self {
        let projected_schema = project_schema(&schema, projection).unwrap();
        let properties = Arc::new(PlanProperties::new(
            EquivalenceProperties::new(projected_schema.clone()),
            Partitioning::UnknownPartitioning(1),
            EmissionType::Incremental,
            Boundedness::Bounded,
        ));
        Self { projected_schema, n, batch_size, properties }
    }
}

impl DisplayAs for CounterExec {
    fn fmt_as(&self, _t: DisplayFormatType, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "CounterExec: n={} batch_size={}", self.n, self.batch_size)
    }
}

impl ExecutionPlan for CounterExec {
    fn name(&self) -> &'static str {
        "CounterExec"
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
        // Produce n values in batches of batch_size.
        let batches: Vec<Result<RecordBatch>> = (0..self.n)
            .step_by(self.batch_size)
            .map(|start| {
                let end = (start + self.batch_size).min(self.n);
                let values: Vec<i64> = (start as i64..end as i64).collect();
                let col: ArrayRef = Arc::new(Int64Array::from(values));
                RecordBatch::try_new(self.projected_schema.clone(), vec![col])
                    .map_err(Into::into) // ArrowError -> DataFusionError
            })
            .collect();

        let stream = futures::stream::iter(batches);
        Ok(Box::pin(RecordBatchStreamAdapter::new(self.projected_schema.clone(), stream)))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let schema = Arc::new(Schema::new(vec![Field::new("id", DataType::Int64, false)]));
    let ctx = SessionContext::new();

    let table = CounterTable { schema, n: 10_000, batch_size: 1_000 };
    ctx.register_table("counter", Arc::new(table))?;

    println!("=== count and sum ===");
    ctx.sql("SELECT COUNT(*) AS n, SUM(id) AS total FROM counter").await?.show().await?;

    println!("\n=== limit pushdown (only 5 rows generated) ===");
    let df = ctx.sql("SELECT * FROM counter LIMIT 5").await?;
    df.clone().explain(true, false)?.show().await?;
    df.show().await?;

    Ok(())
}
