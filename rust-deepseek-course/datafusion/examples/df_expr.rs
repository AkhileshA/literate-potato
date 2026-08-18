//! Unit 04 — Lesson 1: expressions (`Expr` trees).
//!
//! > Run: `cargo run --bin df_expr`
//!
//! In DataFusion every computation is an `Expr` — a tree you can build
//! programmatically, inspect, optimize, and finally evaluate over Arrow
//! columns. SQL text is parsed into these trees; the DataFrame API builds
//! them directly.

use arrow::array::{Float64Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use datafusion::logical_expr::Expr;
use datafusion::prelude::*;
use std::sync::Arc;

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    let ctx = SessionContext::new();
    let schema = Arc::new(Schema::new(vec![
        Field::new("price", DataType::Float64, false),
        Field::new("category", DataType::Utf8, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(Float64Array::from(vec![10.0, 25.0, 5.0, 40.0])),
            Arc::new(StringArray::from(vec!["a", "b", "a", "b"])),
        ],
    )?;
    ctx.register_batch("items", batch)?;

    // --- Build an Expr tree by hand ---------------------------------------
    // Expr:  (price * 0.9) + 0.5
    let discounted: Expr = (col("price") * lit(0.9)) + lit(0.5);

    // Inspect the tree with Debug.
    println!("expr tree:\n{discounted:?}\n");

    // --- Use it in a projection ------------------------------------------
    let df = ctx
        .table("items")
        .await?
        .select(vec![
            col("category"),
            col("price"),
            discounted.alias("discounted"),
        ])? // v54: select is fallible
        // predicate built as an Expr too:
        .filter(col("price").gt(lit(6.0)))?;
    println!("{}", pretty(&df).await?);

    // --- SQL is sugar for the same tree ------------------------------------
    let via_sql = ctx
        .sql("SELECT category, price, (price * 0.9) + 0.5 AS discounted
              FROM items WHERE price > 6.0")
        .await?;
    println!("via SQL:\n{}", pretty(&via_sql).await?);

    Ok(())
}

async fn pretty(df: &datafusion::dataframe::DataFrame) -> datafusion::error::Result<String> {
    let batches = df.clone().collect().await?;
    Ok(arrow::util::pretty::pretty_format_batches(&batches)?.to_string())
}