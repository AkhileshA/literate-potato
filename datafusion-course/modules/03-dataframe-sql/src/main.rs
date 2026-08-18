//! Module 03 — The DataFrame API and the expression system
//!
//! Every SQL query is turned into a tree of logical expressions. The DataFrame
//! API lets you build that same tree programmatically — useful when the query
//! shape is dynamic (unknown columns, generated predicates, etc.).
//!
//! Concepts covered:
//!   * `ctx.table(name)` -> `DataFrame` (lazy)
//!   * `select`, `filter`, `aggregate`, `sort`, `limit`, `join`
//!   * `Expr` helpers: `col`, `lit`, aliases, boolean logic
//!   * `EXPLAIN` / `EXPLAIN ANALYZE`

use datafusion::error::Result;
use datafusion::functions_aggregate::expr_fn::{avg, count, sum};
use datafusion::prelude::*;
use std::path::PathBuf;

fn data_path(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data")
        .join(name)
        .to_string_lossy()
        .to_string()
}

#[tokio::main]
async fn main() -> Result<()> {
    let ctx = SessionContext::new();

    ctx.register_csv("customers", data_path("customers.csv"), CsvReadOptions::new())
        .await?;
    ctx.register_csv("sales", data_path("sales.csv"), CsvReadOptions::new())
        .await?;

    // --- Projection (SELECT) ---------------------------------------------------
    let customers = ctx.table("customers").await?;
    println!("=== select_columns ===");
    customers
        .select_columns(&["id", "name", "country"])?
        .limit(0, Some(3))?
        .show()
        .await?;

    // --- Filter (WHERE) ---------------------------------------------------------
    // `col("age").gt(lit(30))` is `age > 30`. Chain with `.and(...)`.
    println!("=== filter ===");
    ctx.table("customers")
        .await?
        .filter(col("age").gt(lit(30_i64)).and(col("country").eq(lit("US"))))?
        .select(vec![col("name"), col("age")])?
        .show()
        .await?;

    // --- Aggregate (GROUP BY) ---------------------------------------------------
    // `group_expr` defines the keys; `aggr_expr` defines the aggregations.
    println!("=== aggregate (sales per country) ===");
    ctx.table("sales")
        .await?
        .join(
            ctx.table("customers").await?,
            JoinType::Inner,
            &["customer_id"],
            &["id"],
            None,
        )?
        .aggregate(
            vec![col("country")],
            vec![
                count(col("order_id")).alias("orders"),
                sum(col("quantity").mul(col("unit_price"))).alias("revenue"),
                avg(col("unit_price")).alias("avg_price"),
            ],
        )?
        .sort(vec![col("revenue").sort(true, false)])? // desc, nulls last
        .show()
        .await?;

    // --- Expression algebra -----------------------------------------------------
    println!("=== computed columns ===");
    ctx.table("sales")
        .await?
        .select(vec![
            col("order_id"),
            // line_total = quantity * unit_price, rounded to 2 dp
            round(vec![col("quantity").mul(col("unit_price")), lit(2i64)]).alias("line_total"),
            // a CASE-like boolean expression
            when(col("quantity").gt(lit(5_i64)), lit("bulk"))
                .otherwise(lit("small"))?
                .alias("order_kind"),
        ])?
        .limit(0, Some(5))?
        .show()
        .await?;

    // --- Window functions (SQL is more readable here) ---------------------------
    println!("=== window function (SQL) ===");
    ctx.sql(
        r#"
        SELECT order_id, customer_id, product, quantity,
               ROW_NUMBER() OVER (PARTITION BY customer_id ORDER BY order_date) AS rn
        FROM sales
        ORDER BY customer_id, rn
        "#,
    )
    .await?
    .show()
    .await?;

    // --- EXPLAIN ----------------------------------------------------------------
    // The same query explained at three levels of detail.
    let df = ctx
        .sql(
            "SELECT c.country, SUM(s.quantity * s.unit_price) AS revenue \
             FROM customers c JOIN sales s ON c.id = s.customer_id \
             WHERE c.age > 25 GROUP BY c.country ORDER BY revenue DESC",
        )
        .await?;

    println!("=== logical plan ===");
    df.clone().explain(false, false)?.show().await?;

    println!("=== physical plan ===");
    df.clone().explain(false, false)?.collect().await?;
    // `explain(verbose=true)` also shows physical details:
    df.clone().explain(true, false)?.show().await?;

    println!("=== EXPLAIN ANALYZE (execution metrics) ===");
    df.clone().explain(false, true)?.show().await?;

    Ok(())
}
