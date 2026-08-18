//! Module 02 — File sources (CSV, JSON, Parquet, Avro)
//!
//! DataFusion reads files through *listing tables*: a directory (or list of
//! files) is scanned, partitioned in parallel, and decoded into Arrow batches.
//!
//! Concepts covered:
//!   * `ctx.register_csv / register_json / register_parquet / register_avro`
//!   * Schema inference vs. providing a schema explicitly
//!   * Reading with the `DataFrame` API: `ctx.read_csv(...)`
//!   * Writing results back with `DataFrame::write_*`

use datafusion::dataframe::DataFrameWriteOptions;
use datafusion::error::Result;
use datafusion::prelude::*;
use std::path::PathBuf;

// `CARGO_MANIFEST_DIR` is this module's directory at compile time, so the
// `data/` directory shared by the course lives two levels up.
fn data_path(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data")
        .join(name)
        .to_string_lossy()
        .to_string()
}

// A scratch directory for files this module writes.
fn out_path(name: &str) -> String {
    let dir = std::env::temp_dir().join("datafusion-course");
    std::fs::create_dir_all(&dir).ok();
    dir.join(name).to_string_lossy().to_string()
}

#[tokio::main]
async fn main() -> Result<()> {
    let ctx = SessionContext::new();

    // --- CSV -----------------------------------------------------------------
    // `register_csv` makes a file queryable by name from SQL.
    ctx.register_csv("customers", data_path("customers.csv"), CsvReadOptions::new())
        .await?;
    ctx.register_csv("sales", data_path("sales.csv"), CsvReadOptions::new())
        .await?;

    // --- JSON ----------------------------------------------------------------
    ctx.register_json("products", data_path("products.json"), JsonReadOptions::default())
        .await?;

    // --- Avro ----------------------------------------------------------------
    // Avro is read-only in DataFusion (there is no DataFrame::write_avro).
    // The feature flag `avro` must be enabled (see this crate's Cargo.toml).
    ctx.register_avro("people", data_path("people.avro"), AvroReadOptions::default())
        .await?;

    // --- Query across formats -------------------------------------------------
    println!("=== top customers by sales (CSV x CSV) ===");
    ctx.sql(
        r#"
        SELECT c.name, SUM(s.quantity * s.unit_price) AS total
        FROM customers c JOIN sales s ON c.id = s.customer_id
        GROUP BY c.name
        ORDER BY total DESC
        "#,
    )
    .await?
    .show()
    .await?;

    println!("\n=== products (JSON) ===");
    ctx.sql("SELECT product, category, stock FROM products WHERE active = true")
        .await?
        .show()
        .await?;

    println!("\n=== people (Avro) ===");
    ctx.sql("SELECT * FROM people ORDER BY age DESC")
        .await?
        .show()
        .await?;

    // --- Read with the DataFrame API (no registration needed) -----------------
    let df = ctx
        .read_csv(data_path("sales.csv"), CsvReadOptions::new())
        .await?;
    println!("\n=== sales via DataFrame API, filtered ===");
    df.filter(col("unit_price").gt(lit(10.0)))?
        .show()
        .await?;

    // --- Write Parquet and read it back ---------------------------------------
    // DataFusion can turn any query result into Parquet (columnar, compressed).
    let parquet_path = out_path("sales.parquet");
    ctx.sql("SELECT * FROM sales WHERE quantity > 2 ORDER BY order_id")
        .await?
        .write_parquet(&parquet_path, DataFrameWriteOptions::new(), None)
        .await?;
    println!("\n=== wrote {parquet_path} ===");

    let ctx2 = SessionContext::new();
    ctx2.register_parquet("sales_pq", &parquet_path, ParquetReadOptions::default())
        .await?;
    ctx2.sql("SELECT product, SUM(quantity) AS units FROM sales_pq GROUP BY product")
        .await?
        .show()
        .await?;

    // --- Write JSON and read it back ------------------------------------------
    let json_path = out_path("customers.json");
    ctx.sql("SELECT id, name, country FROM customers WHERE country = 'US'")
        .await?
        .write_json(&json_path, DataFrameWriteOptions::new(), None)
        .await?;
    println!("\n=== wrote {json_path} ===");
    ctx2.register_json("us_customers", &json_path, JsonReadOptions::default())
        .await?;
    ctx2.sql("SELECT * FROM us_customers").await?.show().await?;

    Ok(())
}
