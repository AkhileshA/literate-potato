//! Module 09 — Oracle via Arrow Flight SQL
//!
//! Oracle doesn't speak a "RecordBatch wire protocol" natively in the way
//! Kafka/ES do; the modern way to query it from DataFusion is **Arrow Flight
//! SQL** (Oracle 23ai and later expose a Flight SQL endpoint). DataFusion
//! connects to the Flight SQL endpoint, sends SQL, and receives RecordBatches
//! directly — no JDBC, no row-by-row marshalling.
//!
//! Concepts covered:
//!   * `FlightTableFactory` + `FlightSqlDriver`
//!   * `open_table` (programmatic) and `CREATE EXTERNAL TABLE ... STORED AS FLIGHT_SQL`
//!   * running SQL against an Oracle (or any Flight SQL) endpoint
//!
//! Prerequisites: a reachable Flight SQL endpoint. Oracle 23ai+ exposes one
//! natively; set `FLIGHT_SQL_URL` (default `http://localhost:32010`). You can
//! also point this at any other Flight SQL server for local testing.

use datafusion::prelude::SessionContext;
use datafusion_table_providers::flight::sql::{FlightSqlDriver, QUERY};
use datafusion_table_providers::flight::FlightTableFactory;
use std::collections::HashMap;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Configure the Flight SQL endpoint (Oracle 23ai+, or any Flight SQL server).
    let endpoint = std::env::var("FLIGHT_SQL_URL").unwrap_or_else(|_| "http://localhost:32010".into());
    let query = std::env::var("FLIGHT_SQL_QUERY")
        .unwrap_or_else(|_| "SELECT * FROM dual".into());

    let ctx = SessionContext::new();

    // --- Programmatic: open_table ---------------------------------------------
    let flight_sql = FlightTableFactory::new(Arc::new(FlightSqlDriver::new()));
    let table = flight_sql
        .open_table(&endpoint, HashMap::from([(QUERY.into(), query.clone())]))
        .await?;
    ctx.register_table("oracle_data", Arc::new(table))?;

    println!("=== Oracle via Flight SQL ({endpoint}) ===");
    ctx.sql("SELECT * FROM oracle_data").await?.show().await?;

    // --- DDL: CREATE EXTERNAL TABLE ---------------------------------------------
    // Register the factory, then declare the table in SQL.
    ctx.state_ref().write().table_factories_mut().insert("FLIGHT_SQL".into(), Arc::new(flight_sql));
    ctx.sql(&format!(
        r#"CREATE EXTERNAL TABLE oracle_ddl STORED AS FLIGHT_SQL
           LOCATION '{endpoint}'
           OPTIONS ('flight.sql.query' '{query}')"#
    ))
    .await?;

    println!("\n=== via DDL ===");
    ctx.sql("SELECT * FROM oracle_ddl").await?.show().await?;

    Ok(())
}
