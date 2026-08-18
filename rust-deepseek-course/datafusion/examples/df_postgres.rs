//! Unit 06 — Lesson 2: read from PostgreSQL into DataFusion.
//!
//! > Run: `cargo run --bin df_postgres`  (needs Postgres on localhost:5432)
//!
//! Pattern: query Postgres with `tokio-postgres`, map rows → Arrow columns,
//! register the resulting RecordBatch as a DataFusion table, then analyze
//! with SQL.
//!
//! Connection string: see `docker-compose.yml` in this unit — defaults are
//! user=postgres password=postgres db=postgres.
//!
//! Production note: for pushdown-style queries (filters/joins executed inside
//! Postgres) look at the `datafusion-postgres` crate, which provides a
//! `TableProvider` that lets DataFusion push predicates into Postgres.

use arrow::array::{ArrayRef, Float64Array, Int64Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use datafusion::prelude::*;
use std::sync::Arc;

const DSN: &str = "host=localhost user=postgres password=postgres dbname=postgres";

fn pg_err(e: tokio_postgres::Error) -> datafusion::error::DataFusionError {
    datafusion::error::DataFusionError::Execution(e.to_string())
}

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    // 1) Connect. tokio-postgres splits into a client + a background
    //    connection task that must be spawned.
    let (client, connection) = tokio_postgres::connect(DSN, tokio_postgres::NoTls).await
        .map_err(|e| datafusion::error::DataFusionError::Execution(format!(
            "cannot reach Postgres ({e}). Start it with docker-compose from this unit."
        )))?;
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("postgres connection closed: {e}");
        }
    });

    // 2) Create + seed a table (idempotent for re-runs).
    client
        .batch_execute(
            "CREATE TABLE IF NOT EXISTS products (
                 id     BIGINT PRIMARY KEY,
                 name   TEXT NOT NULL,
                 price  DOUBLE PRECISION NOT NULL
             );",
        )
        .await
        .map_err(pg_err)?;
    client
        .batch_execute(
            "INSERT INTO products (id, name, price) VALUES
                 (1, 'keyboard', 49.99),
                 (2, 'mouse',    24.50),
                 (3, 'monitor',  199.00),
                 (4, 'cable',    9.99)
             ON CONFLICT (id) DO NOTHING;",
        )
        .await
        .map_err(pg_err)?;

    // 3) Query Postgres and fetch rows into memory.
    let rows = client
        .query("SELECT id, name, price FROM products ORDER BY id", &[])
        .await
        .map_err(pg_err)?;
    println!("fetched {} rows from Postgres", rows.len());

    // 4) Rows → Arrow columns. `row.get::<T, _>(index)` is the typed accessor.
    let ids: Int64Array = rows.iter().map(|r| r.get::<_, i64>(0)).collect();
    let names: StringArray = rows.iter().map(|r| Some(r.get::<_, &str>(1))).collect();
    let prices: Float64Array = rows.iter().map(|r| r.get::<_, f64>(2)).collect();

    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int64, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("price", DataType::Float64, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![Arc::new(ids) as ArrayRef, Arc::new(names), Arc::new(prices)],
    )?;

    // 5) Register + analyze with DataFusion SQL.
    let ctx = SessionContext::new();
    ctx.register_batch("products", batch)?;

    let df = ctx
        .sql("SELECT name, price,
                     ROUND(price * 1.2, 2) AS price_with_vat
              FROM products
              WHERE price > 20
              ORDER BY price DESC")
        .await?;
    println!("\nresult:\n{}", pretty(&df).await?);
    Ok(())
}

async fn pretty(df: &datafusion::dataframe::DataFrame) -> datafusion::error::Result<String> {
    let batches = df.clone().collect().await?;
    Ok(arrow::util::pretty::pretty_format_batches(&batches)?.to_string())
}