//! Unit 03 — Lesson 1: your first DataFusion query.
//!
//! > Run: `cargo run --bin df_hello`
//!
//! `SessionContext` is the entry point. Create an in-memory table from Arrow
//! batches, then run SQL against it.

use arrow::array::{Float64Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use datafusion::prelude::*;
use std::sync::Arc;

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    // 1) Session context — the "database connection".
    let ctx = SessionContext::new();

    // 2) Build an Arrow batch the old-fashioned way.
    let schema = Arc::new(Schema::new(vec![
        Field::new("city", DataType::Utf8, false),
        Field::new("temp_c", DataType::Float64, false),
    ]));
    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            Arc::new(StringArray::from(vec!["tokyo", "berlin", "nairobi", "paris"])),
            Arc::new(Float64Array::from(vec![28.0, 18.0, 24.0, 22.0])),
        ],
    )?;

    // 3) Register as a SQL-visible table.
    ctx.register_batch("weather", batch)?;

    // 4) Execute SQL. DataFusion returns an async DataFrame; collect() runs it.
    let df = ctx.sql("SELECT * FROM weather").await?;
    let results = df.collect().await?;

    println!("Query result ({:?} rows per batch):", results[0].num_rows());
    let batch = &results[0];
    let cities = batch.column(0).as_any().downcast_ref::<StringArray>().unwrap();
    let temps = batch.column(1).as_any().downcast_ref::<Float64Array>().unwrap();
    for i in 0..batch.num_rows() {
        println!("{:<8} {:>5.1} C", cities.value(i), temps.value(i));
    }
    Ok(())
}