//! Module 12 — Production tuning
//!
//! The knobs you turn in production: parallelism, batch size, memory management,
//! and reading execution metrics. Everything here is `SessionConfig` /
//! `RuntimeEnv` configuration plus `EXPLAIN ANALYZE`.
//!
//! Concepts covered:
//!   * `SessionConfig` — target partitions, batch size
//!   * `RuntimeEnv` with a memory pool (`GreedyMemoryPool`)
//!   * `SET` / `SHOW` for configuration
//!   * `EXPLAIN ANALYZE` for per-operator execution metrics

use datafusion::execution::memory_pool::GreedyMemoryPool;
use datafusion::execution::runtime_env::RuntimeEnvBuilder;
use datafusion::prelude::*;
use std::path::PathBuf;
use std::sync::Arc;

fn data_path(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data")
        .join(name)
        .to_string_lossy()
        .to_string()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // --- 1. SessionConfig: parallelism + batching ------------------------------
    // target_partitions: how many threads/partitions the engine uses.
    // batch_size: how many rows each RecordBatch holds.
    let config = SessionConfig::new()
        .with_target_partitions(4)
        .with_batch_size(1024)
        .with_information_schema(true);

    // --- 2. RuntimeEnv: memory pool ---------------------------------------------
    // A greedy pool caps total memory; queries that need more fail (instead of
    // OOMing the process). Try shrinking this to ~10 MiB and watch the sort
    // below fail with "Not enough memory" — that's the pool working.
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(Arc::new(GreedyMemoryPool::new(512 * 1024 * 1024)))
        .build_arc()?;

    let ctx = SessionContext::new_with_config_rt(config, runtime);

    ctx.register_csv("sales", data_path("sales.csv"), CsvReadOptions::new()).await?;
    ctx.register_csv("customers", data_path("customers.csv"), CsvReadOptions::new()).await?;

    // --- 3. Config via SQL (SET / SHOW) ----------------------------------------
    ctx.sql("SET datafusion.execution.batch_size = 512").await?;
    let bs = ctx.sql("SHOW datafusion.execution.batch_size").await?.collect().await?;
    println!("batch_size = {bs:?}");

    // --- 4. EXPLAIN ANALYZE (metrics) ------------------------------------------
    let df = ctx
        .sql(
            r#"
            SELECT c.country, SUM(s.quantity * s.unit_price) AS revenue
            FROM customers c JOIN sales s ON c.id = s.customer_id
            GROUP BY c.country
            ORDER BY revenue DESC
            "#,
        )
        .await?;

    println!("\n=== EXPLAIN ANALYZE ===");
    df.explain(false, true)?.show().await?;

    // --- 5. The knobs that matter ----------------------------------------------
    println!("\n=== recommended production knobs ===");
    println!("  datafusion.execution.target_partitions = # of CPU cores");
    println!("  datafusion.execution.batch_size = 8192 (default) to 65536 for wide rows");
    println!("  datafusion.execution.parquet.enable_page_index = true");
    println!("  datafusion.execution.use_row_number_estimates_to_optimize_partitioning");
    println!("  RuntimeEnv::memory_pool = GreedyMemoryPool (fail-fast) or FairSpillPool (spill)");

    Ok(())
}
