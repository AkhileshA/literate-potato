//! Unit 04 — Lesson 3: aggregate UDFs (custom `Accumulator`).
//!
//! > Run: `cargo run --bin df_aggr`
//!
//! Aggregates reduce many rows to one per group. DataFusion asks you for an
//! `Accumulator` it can update incrementally across batches. This example
//! implements `mean_trimmed`, which drops the min & max, then averages.
//!
//! (DataFusion 54 uses `ScalarValue` for `Accumulator::state` and
//! `Accumulator::evaluate`.)

use arrow::array::{Array, Float64Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use datafusion::common::ScalarValue;
use datafusion::error::Result as DfResult;
use datafusion::logical_expr::Volatility;
use datafusion::logical_expr::{Accumulator, create_udaf};
use datafusion::prelude::*;
use std::sync::Arc;

#[tokio::main]
async fn main() -> DfResult<()> {
    let ctx = SessionContext::new();

    // --- table: grades (student, score) -----------------------------------
    let schema = Arc::new(Schema::new(vec![
        Field::new("student", DataType::Utf8, false),
        Field::new("score", DataType::Float64, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from(vec![
                "amy", "amy", "amy", "amy", "amy", "bo", "bo", "bo", "bo", "bo",
            ])),
            Arc::new(Float64Array::from(vec![
                90.0, 85.0, 70.0, 95.0, 60.0, 50.0, 80.0, 70.0, 60.0, 40.0,
            ])),
        ],
    )?;
    ctx.register_batch("grades", batch)?;

    // --- register the aggregate UDAF --------------------------------------
    let mean_trimmed = create_udaf(
        "mean_trimmed",
        vec![DataType::Float64],
        Arc::new(DataType::Float64),
        Volatility::Immutable,
        // Factory: produce a fresh Accumulator per group. It receives
        // `AccumulatorArgs`; we ignore them for this simple UDAF.
        Arc::new(|_args| Ok(Box::new(TrimmedMeanAccumulator::default()))),
        Arc::new(vec![DataType::Utf8]), // our state is a comma-joined string
    );
    ctx.register_udaf(mean_trimmed);

    let df = ctx
        .sql("SELECT student, mean_trimmed(score) AS avg_no_outliers
              FROM grades GROUP BY student")
        .await?;
    println!("{}", pretty(&df).await?);

    Ok(())
}

/// Accumulator that buffers all values, then trims min/max and averages.
#[derive(Debug, Default)]
struct TrimmedMeanAccumulator {
    values: Vec<f64>,
}

impl Accumulator for TrimmedMeanAccumulator {
    /// Intermediate state: carried between partial aggregations. We serialize
    /// the buffered values into a comma-joined string (a simplification; real
    /// UDAFs usually use typed lists).
    fn state(&mut self) -> DfResult<Vec<ScalarValue>> {
        let joined = self
            .values
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(",");
        Ok(vec![ScalarValue::Utf8(Some(joined))])
    }

    fn update_batch(&mut self, values: &[ArrayRef]) -> DfResult<()> {
        let arr = values[0].as_any().downcast_ref::<Float64Array>().unwrap();
        self.values.extend(arr.iter().flatten());
        Ok(())
    }

    fn merge_batch(&mut self, states: &[ArrayRef]) -> DfResult<()> {
        let arr = states[0].as_any().downcast_ref::<StringArray>().unwrap();
        for v in arr.iter().flatten() {
            for part in v.split(',') {
                if let Ok(x) = part.parse::<f64>() {
                    self.values.push(x);
                }
            }
        }
        Ok(())
    }

    fn evaluate(&mut self) -> DfResult<ScalarValue> {
        let result = if self.values.len() <= 2 {
            self.values.iter().sum::<f64>() / self.values.len().max(1) as f64
        } else {
            let mut sorted = self.values.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let inner = &sorted[1..sorted.len() - 1]; // drop min & max
            inner.iter().sum::<f64>() / inner.len() as f64
        };
        Ok(ScalarValue::Float64(Some(result)))
    }

    fn size(&self) -> usize {
        std::mem::size_of_val(self) + self.values.len() * std::mem::size_of::<f64>()
    }
}

type ArrayRef = Arc<dyn Array>;

async fn pretty(df: &datafusion::dataframe::DataFrame) -> DfResult<String> {
    let batches = df.clone().collect().await?;
    Ok(arrow::util::pretty::pretty_format_batches(&batches)?.to_string())
}