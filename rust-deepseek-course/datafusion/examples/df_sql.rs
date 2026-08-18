//! Unit 03 — Lesson 2: SQL beyond SELECT *.
//!
//! > Run: `cargo run --bin df_sql`
//!
//! Aggregations, grouping, aliases, ORDER BY, LIMIT — plus a JOIN across two
//! registered tables. This is where DataFusion starts to feel like a database.

use arrow::array::{Int32Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use datafusion::prelude::*;
use std::sync::Arc;

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    let ctx = SessionContext::new();

    // --- Table: sales (region, amount, qty) -------------------------------
    let sales_schema = Arc::new(Schema::new(vec![
        Field::new("region", DataType::Utf8, false),
        Field::new("amount", DataType::Int32, false),
        Field::new("qty", DataType::Int32, false),
    ]));
    let sales = RecordBatch::try_new(
        sales_schema,
        vec![
            Arc::new(StringArray::from(vec!["north", "south", "north", "east", "east", "south"])),
            Arc::new(Int32Array::from(vec![100, 60, 140, 90, 130, 50])),
            Arc::new(Int32Array::from(vec![2, 1, 3, 2, 4, 1])),
        ],
    )?;
    ctx.register_batch("sales", sales)?;

    // --- Table: regions (region, manager) --------------------------------
    let region_schema = Arc::new(Schema::new(vec![
        Field::new("region", DataType::Utf8, false),
        Field::new("manager", DataType::Utf8, false),
    ]));
    let regions = RecordBatch::try_new(
        region_schema,
        vec![
            Arc::new(StringArray::from(vec!["north", "east", "west"])),
            Arc::new(StringArray::from(vec!["amy", "bo", "cy"])),
        ],
    )?;
    ctx.register_batch("regions", regions)?;

    // 1) Aggregation + alias + ORDER BY + LIMIT.
    let agg = ctx
        .sql(
            "SELECT region,
                    SUM(amount) AS revenue,
                    COUNT(*)    AS n_orders
             FROM sales
             GROUP BY region
             ORDER BY revenue DESC
             LIMIT 2",
        )
        .await?;
    println!("top regions:\n{}", pretty(&agg).await?);

    // 2) JOIN two tables.
    let joined = ctx
        .sql(
            "SELECT s.region, s.amount, r.manager
             FROM sales s
             JOIN regions r ON s.region = r.region",
        )
        .await?;
    println!("join:\n{}", pretty(&joined).await?);

    // 3) WHERE + computed expression.
    let filtered = ctx
        .sql("SELECT region, amount, qty, amount / qty AS price_per_unit
              FROM sales
              WHERE amount > 80")
        .await?;
    println!("filtered + computed:\n{}", pretty(&filtered).await?);

    Ok(())
}

/// Print a DataFrame as aligned text.
async fn pretty(df: &datafusion::dataframe::DataFrame) -> datafusion::error::Result<String> {
    let batches = df.clone().collect().await?;
    Ok(arrow::util::pretty::pretty_format_batches(&batches)?.to_string())
}