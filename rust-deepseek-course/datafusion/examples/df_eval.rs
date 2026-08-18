//! Unit 06 — Lesson 4: "Python-eval" for DataFrames.
//!
//! > Run: `cargo run --bin df_eval`
//!
//! You don't know what a function will do until runtime — the function body
//! arrives as a *string*. This example shows how to make that work with
//! DataFusion:
//!
//!   1. `eval_expr` — parse a runtime SQL expression string against a
//!      DataFrame's schema and append the result as a new column. This is
//!      your `eval()`.
//!   2. A late-bound registry — user functions stored as strings, resolved
//!      only when asked for (exactly your "I get the data at runtime" case).
//!   3. Runtime UDF registration — let users *name* a function and supply
//!      a body you register on the fly.
//!
//! All of these return `Result<DataFrame>` — a DataFrame in, a DataFrame out.

use datafusion::arrow::array::{Float64Array, Int32Array, StringArray};
use datafusion::arrow::datatypes::{DataType, Field, Schema};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::common::Column;
use datafusion::logical_expr::{ColumnarValue, Volatility};
use datafusion::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    let ctx = SessionContext::new();

    // A base table to evaluate against.
    let schema = Arc::new(Schema::new(vec![
        Field::new("name", DataType::Utf8, false),
        Field::new("qty", DataType::Int32, false),
        Field::new("price", DataType::Float64, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from(vec!["nut", "bolt", "washer"])),
            Arc::new(Int32Array::from(vec![100, 250, 75])),
            Arc::new(Float64Array::from(vec![1.5, 0.4, 0.05])),
        ],
    )?;
    ctx.register_batch("inventory", batch)?;
    let df = ctx.table("inventory").await?;

    // ------------------------------------------------------------------
    // 1) eval(): the function body is an unknown string at compile time.
    //    We parse it against the DataFrame's schema → Expr → new column.
    // ------------------------------------------------------------------
    let revenue = eval_expr(&ctx, &df, "qty * price", "revenue")?;
    println!("eval('qty * price') ->\n{}", pretty(&revenue).await?);

    // Rejecting garbage is just an error — no crash, no unsafe.
    match eval_expr(&ctx, &df, "qty ** price", "nope") {
        Ok(_) => println!("unexpected: invalid SQL parsed"),
        Err(e) => println!("bad expression rejected cleanly: {e:?}\n"),
    }

    // ------------------------------------------------------------------
    // 2) Late-bound registry: the body is looked up at runtime.
    //    You may not know the function until a user/request provides it.
    // ------------------------------------------------------------------
    let mut registry: HashMap<String, String> = HashMap::new();
    registry.insert("total_value".into(), "SUM(qty * price)".into());

    let user_requested = "total_value"; // e.g. an API query parameter
    if let Some(body) = registry.get(user_requested) {
        // An aggregate body: build the SQL fully at runtime.
        let sql = format!("SELECT {body} AS result FROM inventory");
        let out = ctx.sql(&sql).await?;
        println!("registry['{user_requested}'] = '{body}'\n{body} ->\n{}", pretty(&out).await?);
    }

    // ------------------------------------------------------------------
    // 3) Users can *name* a function with a body you register at runtime.
    // ------------------------------------------------------------------
    register_custom_functions(&ctx).await?;
    let df2 = ctx
        .sql("SELECT name, markup(qty * price) AS marked_up FROM inventory")
        .await?;
    println!("runtime-registered UDF ->\n{}", pretty(&df2).await?);

    // ------------------------------------------------------------------
    // 4) eval() can even compose: column refs + UDFs + literals.
    // ------------------------------------------------------------------
    let with_markup = eval_expr(&ctx, &df, "markup(price) + 0.10", "priced")?;
    println!("composed eval ->\n{}", pretty(&with_markup).await?);

    Ok(())
}

/// THE eval(): `sql` is an unknown-at-compile-time expression over `df`'s
/// columns. Returns a new DataFrame with the result appended as `out_name`.
///
/// This is the DataFusion equivalent of `df.eval("x * 2")` in Python
/// dataframe libraries.
fn eval_expr(
    ctx: &SessionContext,
    df: &datafusion::dataframe::DataFrame,
    sql: &str,
    out_name: &str,
) -> datafusion::error::Result<datafusion::dataframe::DataFrame> {
    // 1. Parse the string into a logical Expr, resolving columns against the
    //    DataFrame's schema (unknown columns / bad syntax → Err).
    let expr = ctx.state().create_logical_expr(sql, df.schema())?;
    // 2. Append it as a new column — DataFrame in, DataFrame out.
    df.clone().with_column(out_name, expr)
}

/// Register a UDF by (name, body) at runtime. Here the "body" is baked in,
/// but in a real system the name/body pair would come from config or an API.
async fn register_custom_functions(ctx: &SessionContext) -> datafusion::error::Result<()> {
    let markup = create_udf(
        "markup",
        vec![DataType::Float64],
        DataType::Float64,
        Volatility::Immutable,
        Arc::new(|values: &[ColumnarValue]| {
            // Double any number that comes in (a stand-in for arbitrary code).
            let base: Float64Array = match &values[0] {
                ColumnarValue::Array(a) => {
                    a.as_any().downcast_ref::<Float64Array>().unwrap().clone()
                }
                ColumnarValue::Scalar(s) => s
                    .to_array_of_size(1)?
                    .as_any()
                    .downcast_ref::<Float64Array>()
                    .unwrap()
                    .clone(),
            };
            let doubled = base.iter().map(|v| v.map(|x| x * 2.0)).collect::<Float64Array>();
            Ok(ColumnarValue::Array(Arc::new(doubled)))
        }),
    );
    ctx.register_udf(markup);
    Ok(())
}

async fn pretty(df: &datafusion::dataframe::DataFrame) -> datafusion::error::Result<String> {
    let batches = df.clone().collect().await?;
    Ok(arrow::util::pretty::pretty_format_batches(&batches)?.to_string())
}

// Keep the Column import referenced for the lesson text (used in expr
// resolution when building dynamic column references).
#[allow(dead_code)]
fn _column_ref(name: &str) -> Column {
    Column::from_name(name)
}