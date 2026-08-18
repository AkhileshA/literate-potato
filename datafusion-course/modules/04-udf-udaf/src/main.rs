//! Module 04 — Custom functions (UDF & UDAF)
//!
//! When the ~250 built-in functions aren't enough, register your own:
//!   * **Scalar UDF** — one row in, one row out (`discount(price, rate)`).
//!   * **Aggregate UDAF** — many rows in, one row out (`geomean(x)`).
//!
//! A UDF gets `&[ColumnarValue]` (arrays or scalars) and returns one
//! `ColumnarValue`. A UDAF provides an `Accumulator` with per-partition state
//! that DataFusion merges in parallel.

use datafusion::arrow::array::{ArrayRef, Float64Array, Int64Array};
use datafusion::arrow::datatypes::DataType;
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::error::{DataFusionError, Result};
use datafusion::logical_expr::{
    Accumulator, ColumnarValue, Volatility, create_udaf, create_udf,
};
use datafusion::prelude::*;
use datafusion::scalar::ScalarValue;
use std::sync::Arc;

// --- Scalar UDF: discount(price, rate) = price * (1 - rate) -------------------

/// Materialize a Float64 column from a `ColumnarValue`, broadcasting scalars.
fn float64_col(arg: &ColumnarValue, len: usize) -> Vec<f64> {
    match arg {
        ColumnarValue::Scalar(ScalarValue::Float64(Some(v))) => vec![*v; len],
        ColumnarValue::Scalar(ScalarValue::Float64(None)) => vec![0.0; len],
        ColumnarValue::Array(a) => {
            let arr = a.as_any().downcast_ref::<Float64Array>().unwrap();
            arr.iter().map(|v| v.unwrap_or(0.0)).collect()
        }
        _ => vec![0.0; len],
    }
}

fn discount_impl(args: &[ColumnarValue]) -> Result<ColumnarValue> {
    if args.len() != 2 {
        return Err(DataFusionError::Execution(
            "discount expects 2 arguments (price, rate)".to_string(),
        ));
    }
    let len = args
        .iter()
        .find_map(|a| match a {
            ColumnarValue::Array(a) => Some(a.len()),
            _ => None,
        })
        .unwrap_or(1);

    let price = float64_col(&args[0], len);
    let rate = float64_col(&args[1], len);
    let out: Float64Array = (0..len)
        .map(|i| price[i] * (1.0 - rate[i]))
        .collect();

    Ok(ColumnarValue::Array(Arc::new(out)))
}

// --- Aggregate UDAF: geomean(x) = exp(mean(ln(x))) -----------------------------

#[derive(Debug)]
struct GeoMeanAccumulator {
    count: i64,
    log_sum: f64,
}

impl Accumulator for GeoMeanAccumulator {
    fn state(&mut self) -> Result<Vec<ScalarValue>> {
        Ok(vec![
            ScalarValue::from(self.count),
            ScalarValue::from(self.log_sum),
        ])
    }

    fn update_batch(&mut self, values: &[ArrayRef]) -> Result<()> {
        let arr = values[0]
            .as_any()
            .downcast_ref::<Float64Array>()
            .ok_or_else(|| DataFusionError::Internal("expected Float64".into()))?;
        for v in arr.iter().flatten() {
            self.count += 1;
            self.log_sum += v.ln();
        }
        Ok(())
    }

    fn merge_batch(&mut self, states: &[ArrayRef]) -> Result<()> {
        let counts = states[0]
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or_else(|| DataFusionError::Internal("expected Int64".into()))?;
        let sums = states[1]
            .as_any()
            .downcast_ref::<Float64Array>()
            .ok_or_else(|| DataFusionError::Internal("expected Float64".into()))?;
        for i in 0..counts.len() {
            self.count += counts.value(i);
            self.log_sum += sums.value(i);
        }
        Ok(())
    }

    fn evaluate(&mut self) -> Result<ScalarValue> {
        if self.count == 0 {
            return Ok(ScalarValue::Float64(None));
        }
        Ok(ScalarValue::from((self.log_sum / self.count as f64).exp()))
    }

    fn size(&self) -> usize {
        std::mem::size_of_val(self)
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let ctx = SessionContext::new();

    // Register the scalar UDF (clone: we still want the handle for the API demo).
    let discount = create_udf(
        "discount",
        vec![DataType::Float64, DataType::Float64],
        DataType::Float64,
        Volatility::Immutable,
        Arc::new(discount_impl),
    );
    ctx.register_udf(discount.clone());

    // Register the aggregate UDAF.
    let geomean = create_udaf(
        "geomean",
        vec![DataType::Float64],
        Arc::new(DataType::Float64),
        Volatility::Immutable,
        Arc::new(|_| Ok(Box::new(GeoMeanAccumulator { count: 0, log_sum: 0.0 }))),
        Arc::new(vec![DataType::Int64, DataType::Float64]),
    );
    ctx.register_udaf(geomean);

    // Build a small in-memory table.
    let batch = RecordBatch::try_from_iter(vec![
        ("price", Arc::new(Float64Array::from(vec![100.0, 200.0, 50.0])) as ArrayRef),
    ])?;
    ctx.register_batch("prices", batch)?;

    println!("=== scalar UDF (SQL) ===");
    ctx.sql("SELECT price, discount(price, 0.1) AS discounted FROM prices")
        .await?
        .show()
        .await?;

    println!("\n=== scalar UDF (DataFrame API) ===");
    // `ScalarUDF::call(args)` builds the Expr programmatically.
    ctx.table("prices")
        .await?
        .select(vec![
            col("price"),
            discount.call(vec![col("price"), lit(0.1_f64)]).alias("discounted"),
        ])?
        .show()
        .await?;

    println!("\n=== aggregate UDAF (SQL) ===");
    ctx.sql("SELECT geomean(price) AS geo_mean, AVG(price) AS arith_mean FROM prices")
        .await?
        .show()
        .await?;

    Ok(())
}
