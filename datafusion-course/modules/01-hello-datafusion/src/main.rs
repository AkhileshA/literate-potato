//! Module 01 — Hello DataFusion
//!
//! The absolute minimum: build a `SessionContext`, put some data in it as an
//! in-memory Arrow table, run SQL, and inspect the results.
//!
//! Concepts covered:
//!   * `SessionContext` — the entry point; owns state and plans queries.
//!   * Arrow `RecordBatch` / `Schema` — the columnar in-memory representation.
//!   * `MemTable` — the simplest `TableProvider` (data already in memory).
//!   * `ctx.sql(...)` -> `DataFrame` -> `.collect()` -> `Vec<RecordBatch>`.
//!   * The query lifecycle: parse -> plan -> optimize -> physical -> execute.

use datafusion::arrow::array::{Int64Array, StringArray};
use datafusion::arrow::datatypes::{DataType, Field, Schema};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::datasource::MemTable;
use datafusion::error::Result;
use datafusion::prelude::*;
use std::sync::Arc;

/// Build a tiny in-memory table as a single Arrow `RecordBatch`.
fn make_people_table() -> Result<RecordBatch> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int64, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("age", DataType::Int64, false),
    ]));

    let id = Int64Array::from(vec![1, 2, 3, 4]);
    let name = StringArray::from(vec!["Alice", "Bob", "Carol", "Dave"]);
    let age = Int64Array::from(vec![34, 29, 41, 52]);

    Ok(RecordBatch::try_new(schema, vec![Arc::new(id), Arc::new(name), Arc::new(age)])?)
}

#[tokio::main]
async fn main() -> Result<()> {
    // 1. A `SessionContext` is your workspace. In later modules we attach
    //    file sources, object stores, and custom table providers to it.
    let ctx = SessionContext::new();

    // 2. Wrap the batch in a MemTable and register it under the name "people".
    let batch = make_people_table()?;
    let mem_table = MemTable::try_new(batch.schema(), vec![vec![batch]])?;
    ctx.register_table("people", Arc::new(mem_table))?;

    // 3. Run SQL. `.await?` returns a logical `DataFrame` — nothing has run yet.
    let df = ctx.sql("SELECT name, age FROM people WHERE age >= 30 ORDER BY age DESC").await?;

    // 4. `.collect()` executes the plan and materializes the result as Arrow
    //    `RecordBatch`es (the physical, columnar result).
    let results: Vec<RecordBatch> = df.clone().collect().await?;

    // 5. Print. DataFusion has a convenient `.show()` for quick looks too.
    println!("=== raw RecordBatches ===");
    for batch in &results {
        println!("{batch:?}");
    }

    println!("\n=== pretty ===");
    // Re-run via show (or use `.clone()` on the DataFrame to avoid re-planning).
    df.clone().show().await?;

    // 6. Peek at the plans — a taste of module 11.
    println!("\n=== logical plan ===");
    println!("{}", df.logical_plan().display_indent());

    Ok(())
}
