//! Unit 03 — Lesson 3: the DataFrame API (no SQL strings).
//!
//! > Run: `cargo run --bin df_dataframe`
//!
//! `DataFrame` is a typed, programmatic alternative to SQL. Every method is
//! checked at compile time; the same engine plans it underneath.

use arrow::array::{Int32Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use datafusion::prelude::*;
use std::sync::Arc;

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    let ctx = SessionContext::new();

    let schema = Arc::new(Schema::new(vec![
        Field::new("name", DataType::Utf8, false),
        Field::new("score", DataType::Int32, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from(vec!["ada", "grace", "alan", "linus"])),
            Arc::new(Int32Array::from(vec![95, 88, 91, 78])),
        ],
    )?;
    ctx.register_batch("students", batch)?;

    // Build a DataFrame from SQL, then chain typed operations.
    // NOTE (v54): `.filter` / `.select` are fallible, so they need `?`.
    let df = ctx
        .sql("SELECT * FROM students")
        .await?
        .filter(col("score").gt(lit(85)))?                     // WHERE score > 85
        .select(vec![
            col("name"),
            (col("score") * lit(2)).alias("double_score"),     // alias wraps the WHOLE expr
        ])?
        .sort(vec![col("score").sort(false, false)])?          // ORDER BY score DESC
        .limit(0, Some(2))?;                                   // LIMIT 2

    println!("dataframe plan:\n{}", df.logical_plan().display_indent());
    println!("result:\n{}", pretty(&df).await?);

    Ok(())
}

async fn pretty(df: &datafusion::dataframe::DataFrame) -> datafusion::error::Result<String> {
    let batches = df.clone().collect().await?;
    Ok(arrow::util::pretty::pretty_format_batches(&batches)?.to_string())
}