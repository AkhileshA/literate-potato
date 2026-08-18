//! Module 05 — Federated queries over PostgreSQL
//!
//! DataFusion has no "server"; instead you point it at other systems and query
//! them through `TableProvider`s. Here we use the community
//! `datafusion-table-providers` crate to read PostgreSQL tables, letting us
//! JOIN Postgres data with local files in a single SQL query.
//!
//! Concepts covered:
//!   * building a connection pool and a `PostgresTableFactory`
//!   * registering a catalog (`postgres.public.*`) and individual tables
//!   * predicate/projection pushdown into Postgres (EXPLAIN shows it)
//!
//! Prerequisites: `docker compose up -d` (starts Postgres + seeds it).

use datafusion::prelude::SessionContext;
use datafusion::sql::TableReference;
use datafusion_table_providers::{
    common::DatabaseCatalogProvider,
    postgres::PostgresTableFactory,
    sql::db_connection_pool::postgrespool::PostgresConnectionPool,
    util::secrets::to_secret_map,
};
use std::collections::HashMap;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // --- Connection parameters (matches docker-compose.yml) --------------------
    let params = to_secret_map(HashMap::from([
        ("host".to_string(), "localhost".to_string()),
        ("user".to_string(), "postgres".to_string()),
        ("db".to_string(), "postgres_db".to_string()),
        ("pass".to_string(), "password".to_string()),
        ("port".to_string(), "5432".to_string()),
        ("sslmode".to_string(), "disable".to_string()),
    ]));

    let pool = Arc::new(PostgresConnectionPool::new(params).await?);
    let table_factory = PostgresTableFactory::new(pool.clone());

    let ctx = SessionContext::new();

    // --- Option 1: register a whole catalog (catalog.schema.table) -------------
    let catalog = DatabaseCatalogProvider::try_new(pool).await?;
    ctx.register_catalog("postgres", Arc::new(catalog));

    println!("=== companies table (via postgres catalog) ===");
    ctx.sql("SELECT * FROM postgres.public.companies ORDER BY revenue DESC")
        .await?
        .show()
        .await?;

    // --- Option 2: register a single table under a local name ------------------
    ctx.register_table(
        "companies",
        table_factory
            .table_provider(TableReference::bare("companies"))
            .await?,
    )?;
    ctx.register_table(
        "sales",
        table_factory
            .table_provider(TableReference::bare("sales"))
            .await?,
    )?;

    // --- Federated aggregation over Postgres -----------------------------------
    println!("\n=== revenue by sector ===");
    ctx.sql(
        r#"
        SELECT sector, COUNT(*) AS companies, SUM(revenue) AS total_revenue
        FROM companies
        GROUP BY sector
        ORDER BY total_revenue DESC
        "#,
    )
    .await?
    .show()
    .await?;

    // --- Join two Postgres tables ----------------------------------------------
    println!("\n=== join companies x sales ===");
    ctx.sql(
        r#"
        SELECT c.name, c.sector, s.region, s.amount
        FROM companies c JOIN sales s ON c.id = s.company_id
        ORDER BY s.amount DESC
        LIMIT 10
        "#,
    )
    .await?
    .show()
    .await?;

    // --- Predicate + projection pushdown ---------------------------------------
    // DataFusion rewrites this into a single Postgres query with WHERE and
    // column selection, rather than pulling the whole table. Watch the
    // physical plan for a `PostgresExec` with `filters` and `projection`.
    println!("\n=== EXPLAIN (note pushdown) ===");
    let df = ctx
        .sql("SELECT name, revenue FROM companies WHERE sector = 'Software'")
        .await?;
    df.clone().explain(true, false)?.show().await?;

    Ok(())
}
