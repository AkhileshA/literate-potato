//! Unit 05 — Lesson 2: a custom logical `OptimizerRule`.
//!
//! > Run: `cargo run --bin df_ext_rule`
//!
//! Optimizer rules rewrite a `LogicalPlan` into an equivalent, faster form.
//! Here we demonstrate the modern "rewrite" API: traverse the plan bottom-up
//! and replace `col = const` comparisons with a call to our own UDF.

use datafusion::common::tree_node::{Transformed, TreeNode};
use datafusion::common::{Result, ScalarValue};
use datafusion::logical_expr::expr::ScalarFunction;
use datafusion::logical_expr::{
    BinaryExpr, ColumnarValue, Expr, LogicalPlan, Operator, ScalarUDF, ScalarUDFImpl,
    Signature, Volatility,
};
use datafusion::optimizer::ApplyOrder;
use datafusion::optimizer::{OptimizerConfig, OptimizerRule};
use datafusion::prelude::*;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    // A plain session...
    let ctx = SessionContext::new();
    // ...with our rule registered globally.
    ctx.add_optimizer_rule(Arc::new(EqToUdfRule {}));

    ctx.register_batch("person", person_batch())?;

    let sql = "SELECT * FROM person WHERE age = 22";
    let plan = ctx.sql(sql).await?.into_optimized_plan()?;
    println!("optimized plan:\n{}\n", plan.display_indent());

    // The rule rewrote `age = 22` into `my_eq(person.age, Int32(22))` and the
    // UDF always returns true, so the filter matches *all* rows:
    let batches = ctx.sql(sql).await?.collect().await?;
    println!("{}", arrow::util::pretty::pretty_format_batches(&batches)?);

    // A query without `=` is untouched:
    let plan2 = ctx.sql("SELECT * FROM person WHERE age > 22").await?.into_optimized_plan()?;
    println!("untouched plan:\n{}", plan2.display_indent());

    Ok(())
}

/// ---------------------------------------------------------------------------
/// The rule: bottom-up rewrite of every expression in the plan.
/// ---------------------------------------------------------------------------
#[derive(Debug, Default)]
struct EqToUdfRule {}

impl OptimizerRule for EqToUdfRule {
    fn name(&self) -> &str {
        "eq_to_udf_rule"
    }

    fn supports_rewrite(&self) -> bool {
        true
    }

    fn apply_order(&self) -> Option<ApplyOrder> {
        Some(ApplyOrder::BottomUp)
    }

    fn rewrite(
        &self,
        plan: LogicalPlan,
        _config: &dyn OptimizerConfig,
    ) -> Result<Transformed<LogicalPlan>> {
        // map_expressions visits every expression attached to this plan node;
        // recursion through the tree is handled by the optimizer.
        plan.map_expressions(|expr| self.rewrite_expr(expr))
    }
}

impl EqToUdfRule {
    /// `a = const`  ->  `my_eq(a, const)`   (bottom-up over the expr tree)
    fn rewrite_expr(&self, expr: Expr) -> Result<Transformed<Expr>> {
        expr.transform_up(|expr| match expr {
            Expr::BinaryExpr(BinaryExpr { left, op: Operator::Eq, right }) => {
                // only rewrite when one side is a constant
                if is_const(&left) || is_const(&right) {
                    Ok(Transformed::yes(Expr::ScalarFunction(
                        ScalarFunction::new_udf(
                            Arc::new(ScalarUDF::new_from_impl(AlwaysTrueUdf::new())),
                            vec![*left, *right],
                        ),
                    )))
                } else {
                    Ok(Transformed::no(Expr::BinaryExpr(BinaryExpr {
                        left,
                        op: Operator::Eq,
                        right,
                    })))
                }
            }
            other => Ok(Transformed::no(other)),
        })
    }
}

fn is_const(e: &Expr) -> bool {
    matches!(e, Expr::Literal(..))
}

/// ---------------------------------------------------------------------------
/// A trivial scalar UDF used by the rule (always returns true).
/// ---------------------------------------------------------------------------
#[derive(Debug, PartialEq, Eq, Hash)]
struct AlwaysTrueUdf {
    signature: Signature,
}

impl AlwaysTrueUdf {
    fn new() -> Self {
        Self {
            signature: Signature::any(2, Volatility::Immutable),
        }
    }
}

impl ScalarUDFImpl for AlwaysTrueUdf {
    fn name(&self) -> &str {
        "my_eq"
    }
    fn signature(&self) -> &Signature {
        &self.signature
    }
    fn return_type(&self, _arg_types: &[arrow::datatypes::DataType]) -> Result<arrow::datatypes::DataType> {
        Ok(arrow::datatypes::DataType::Boolean)
    }
    fn invoke_with_args(
        &self,
        _args: datafusion::logical_expr::ScalarFunctionArgs,
    ) -> Result<ColumnarValue> {
        // Simplification for teaching: ignore inputs, return `true` everywhere.
        Ok(ColumnarValue::Scalar(ScalarValue::Boolean(Some(true))))
    }
}

fn person_batch() -> arrow::record_batch::RecordBatch {
    let schema = Arc::new(arrow::datatypes::Schema::new(vec![
        arrow::datatypes::Field::new("name", arrow::datatypes::DataType::Utf8, false),
        arrow::datatypes::Field::new("age", arrow::datatypes::DataType::Int32, false),
    ]));
    arrow::record_batch::RecordBatch::try_new(
        schema,
        vec![
            Arc::new(arrow::array::StringArray::from(vec!["Andy", "Andrew", "Oleks"])),
            Arc::new(arrow::array::Int32Array::from(vec![11, 22, 33])),
        ],
    )
    .unwrap()
}