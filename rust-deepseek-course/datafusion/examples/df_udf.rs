//! Unit 04 — Lesson 2: scalar UDFs (user-defined functions).
//!
//! > Run: `cargo run --bin df_udf`
//!
//! Extend the engine with your own functions. In DataFusion 54 a scalar UDF's
//! implementation receives `ColumnarValue`s (arrays *or* scalars) and returns
//! one `ColumnarValue`.

use arrow::array::{Array, Float32Array, StringArray};
use arrow::datatypes::DataType;
use datafusion::logical_expr::Volatility;
use datafusion::logical_expr::{ColumnarValue, create_udf};
use datafusion::prelude::*;
use std::sync::Arc;

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    let ctx = SessionContext::new();
    ctx.register_batch("measurements", make_data())?;

    // 1) Define the scalar function implementation.
    let to_f = |values: &[ColumnarValue]| {
        // Input may be an array column, or a single scalar.
        let celsius = match &values[0] {
            ColumnarValue::Array(arr) => {
                arr.as_any().downcast_ref::<Float32Array>().unwrap().clone()
            }
            ColumnarValue::Scalar(datafusion::common::ScalarValue::Float32(Some(v))) => {
                Float32Array::from(vec![*v])
            }
            other => {
                return Err(datafusion::common::DataFusionError::Internal(format!(
                    "unexpected input: {other:?}"
                )))
            }
        };
        let out = celsius.iter().map(|c| c.map(|c| c * 9.0 / 5.0 + 32.0)).collect::<Float32Array>();
        Ok(ColumnarValue::Array(Arc::new(out)))
    };
    let to_f = create_udf(
        "celsius_to_fahrenheit",
        vec![DataType::Float32],
        DataType::Float32,
        Volatility::Immutable,
        Arc::new(to_f),
    );
    ctx.register_udf(to_f.clone());

    // 2) Use it in SQL.
    let df = ctx
        .sql("SELECT city, temp_c, celsius_to_fahrenheit(temp_c) AS temp_f
              FROM measurements")
        .await?;
    println!("{}", pretty(&df).await?);

    Ok(())
}

fn make_data() -> arrow::record_batch::RecordBatch {
    let schema = Arc::new(arrow::datatypes::Schema::new(vec![
        arrow::datatypes::Field::new("city", DataType::Utf8, false),
        arrow::datatypes::Field::new("temp_c", DataType::Float32, false),
    ]));
    arrow::record_batch::RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from(vec!["kyoto", "oslo", "sydney"])),
            Arc::new(Float32Array::from(vec![27.0, 12.0, 21.0])),
        ],
    )
    .unwrap()
}

async fn pretty(df: &datafusion::dataframe::DataFrame) -> datafusion::error::Result<String> {
    let batches = df.clone().collect().await?;
    Ok(arrow::util::pretty::pretty_format_batches(&batches)?.to_string())
}