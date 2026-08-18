//! Unit 06 — Lesson 3: read from Oracle Database into DataFusion.
//!
//! > Run: `cargo run --bin df_oracle`  (needs Oracle on localhost:1521)
//!
//! The `oracle` crate is *synchronous* — it talks to Oracle via ODPI-C.
//! We wrap the blocking call in `tokio::task::spawn_blocking` so it composes
//! with DataFusion's async world, then map rows → Arrow columns → table.
//!
//! Connection string: `user/password@host:port/service_name`. The included
//! docker-compose.yml runs Oracle Free with user `scott`, password `tiger`,
//! service `FREEPDB1`.

use arrow::array::{ArrayRef, Float64Array, Int64Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use datafusion::prelude::*;
use std::sync::Arc;

// Connection info: user scott / password tiger / service FREEPDB1 — matches
// the docker-compose.yml in this unit. (oracle 0.6 connects with
// `username, password, connect_string` — there is no `Auth` type.)

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    // 1) Oracle client is synchronous → run the whole interaction on the
    //    blocking thread pool so the async runtime stays responsive.
    let rows: Vec<(i64, String, f64)> = tokio::task::spawn_blocking(|| -> std::result::Result<_, String> {
        let conn = oracle::Connection::connect("scott", "tiger", "localhost:1521/FREEPDB1")
            .map_err(|e| e.to_string())?;

        // Create + seed (idempotent). Note Oracle has no `CREATE TABLE IF NOT
        // EXISTS`; DROP/CREATE keeps re-runs clean.
        conn.execute("BEGIN EXECUTE IMMEDIATE 'DROP TABLE products';
                       EXCEPTION WHEN OTHERS THEN NULL; END;", &[])
            .map_err(|e| e.to_string())?;
        conn.execute(
            "CREATE TABLE products (
                 id    NUMBER(10) PRIMARY KEY,
                 name  VARCHAR2(50) NOT NULL,
                 price NUMBER(10,2) NOT NULL
             )",
            &[],
        )
        .map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO products (id, name, price) VALUES
                 (1, 'keyboard', 49.99), (2, 'mouse', 24.50),
                 (3, 'monitor', 199.00), (4, 'cable', 9.99)",
            &[],
        )
        .map_err(|e| e.to_string())?;

        // Query. `query_as` maps each row into a Rust tuple via FromSql.
        let rows = conn
            .query_as::<(i64, String, f64)>(
                "SELECT id, name, price FROM products ORDER BY id",
                &[],
            )
            .map_err(|e| e.to_string())?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| datafusion::error::DataFusionError::Execution(format!("join error: {e}")))?
    .map_err(|e: String| {
        datafusion::error::DataFusionError::Execution(format!(
            "cannot reach Oracle ({e}). Start it with docker-compose from this unit."
        ))
    })?;
    println!("fetched {} rows from Oracle", rows.len());

    // 2) Rows → Arrow columns.
    let ids: Int64Array = rows.iter().map(|(id, _, _)| *id).collect();
    let names: StringArray = rows.iter().map(|(_, name, _)| Some(name.as_str())).collect();
    let prices: Float64Array = rows.iter().map(|(_, _, price)| *price).collect();

    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int64, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("price", DataType::Float64, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![Arc::new(ids) as ArrayRef, Arc::new(names), Arc::new(prices)],
    )?;

    // 3) Register + analyze with DataFusion SQL. Same code as the Postgres
    //    example — after the fetch, every source looks identical.
    let ctx = SessionContext::new();
    ctx.register_batch("products", batch)?;

    let df = ctx
        .sql("SELECT name, price, price * 0.8 AS sale_price
              FROM products
              WHERE price > 20
              ORDER BY sale_price DESC")
        .await?;
    println!("\nresult:\n{}", pretty(&df).await?);
    Ok(())
}

async fn pretty(df: &datafusion::dataframe::DataFrame) -> datafusion::error::Result<String> {
    let batches = df.clone().collect().await?;
    Ok(arrow::util::pretty::pretty_format_batches(&batches)?.to_string())
}