//! Module 11 — Query optimization: writing a custom optimizer rule
//!
//! DataFusion's query optimizer rewrites the *logical plan* before execution.
//! You can register your own rules via `SessionStateBuilder`. Here we write a
//! "safety" rule that caps every `LIMIT` at 1000 rows.
//!
//! Concepts covered:
//!   * `LogicalPlan` tree traversal (`Limit` node)
//!   * `OptimizerRule::rewrite` + `Transformed::yes/no`
//!   * `SessionStateBuilder::with_optimizer_rule`
//!   * `SessionContext::new_with_state`

use datafusion::common::tree_node::Transformed;
use datafusion::execution::session_state::SessionStateBuilder;
use datafusion::logical_expr::LogicalPlan;
use datafusion::optimizer::{ApplyOrder, OptimizerConfig, OptimizerRule};
use datafusion::prelude::*;
use datafusion::scalar::ScalarValue;
use std::sync::Arc;

/// Cap every LIMIT at 1000 rows. A "guardrail" rule: useful when exposing a
/// shared DataFusion session to untrusted queries.
#[derive(Debug)]
struct LimitCapRule {
    cap: usize,
}

impl OptimizerRule for LimitCapRule {
    fn name(&self) -> &str {
        "limit_cap"
    }

    fn apply_order(&self) -> Option<ApplyOrder> {
        // Let the optimizer traverse the tree top-down and call rewrite() on
        // every node. We only need to act on Limit nodes.
        Some(ApplyOrder::TopDown)
    }

    fn rewrite(
        &self,
        plan: LogicalPlan,
        _config: &dyn OptimizerConfig,
    ) -> datafusion::error::Result<Transformed<LogicalPlan>> {
        match plan {
            LogicalPlan::Limit(limit) => {
                // If fetch > cap, rewrite it to cap.
                let capped = match &limit.fetch {
                    Some(expr) => match expr.as_ref() {
                        Expr::Literal(ScalarValue::Int64(Some(v)), _) if *v as usize > self.cap => {
                            Some(Box::new(lit(self.cap as i64)))
                        }
                        _ => None,
                    },
                    None => None,
                };

                match capped {
                    Some(new_fetch) => {
                        let new_limit = datafusion::logical_expr::logical_plan::Limit {
                            skip: limit.skip,
                            fetch: Some(new_fetch),
                            input: limit.input,
                        };
                        Ok(Transformed::yes(LogicalPlan::Limit(new_limit)))
                    }
                    None => Ok(Transformed::no(LogicalPlan::Limit(limit))),
                }
            }
            _ => Ok(Transformed::no(plan)),
        }
    }
}

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    // Build a SessionContext with our custom rule.
    let state = SessionStateBuilder::new_with_default_features()
        .with_optimizer_rule(Arc::new(LimitCapRule { cap: 1000 }))
        .build();
    let ctx = SessionContext::new_with_state(state);

    ctx.register_csv(
        "customers",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/customers.csv"),
        CsvReadOptions::new(),
    )
    .await?;

    // The rule caps LIMIT 10000 -> LIMIT 1000.
    let df = ctx.sql("SELECT id, name FROM customers LIMIT 10000").await?;
    println!("=== plan with capped LIMIT ===");
    df.clone().explain(false, false)?.show().await?;
    df.show().await?;

    Ok(())
}
