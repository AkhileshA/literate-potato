//! Unit 02 — Lesson 3: Parquet — compressed, columnar file format.
//!
//! > Run: `cargo run --bin arrow_parquet`
//!
//! Parquet is the open, compressed columnar format (from the Hadoop world).
//! It's DataFusion's default storage and pairs beautifully with Arrow.

use arrow::array::{Float64Array, Int32Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use parquet::arrow::{ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder};
use std::fs::File;
use std::sync::Arc;

fn main() -> arrow::error::Result<()> {
    let path = "/tmp/example.parquet";

    // Build schema + batch.
    let schema = Arc::new(Schema::new(vec![
        Field::new("name", DataType::Utf8, false),
        Field::new("age", DataType::Int32, false),
        Field::new("height_m", DataType::Float64, false),
    ]));
    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            Arc::new(StringArray::from(vec!["ada", "grace", "alan"])),
            Arc::new(Int32Array::from(vec![36, 39, 41])),
            Arc::new(Float64Array::from(vec![1.65, 1.7, 1.83])),
        ],
    )?;

    // WRITE
    {
        let file = File::create(path)?;
        let mut writer = ArrowWriter::try_new(file, schema.clone(), None)?;
        writer.write(&batch)?;
        writer.close()?;
    }
    println!("wrote {path}");

    // READ back
    let file = File::open(path)?;
    let builder = ParquetRecordBatchReaderBuilder::try_new(file)?;
    println!("parquet schema:\n{}", builder.schema());
    let reader = builder.build()?;
    for maybe in reader {
        let b = maybe?;
        println!(
            "batch with {} rows:\n{}",
            b.num_rows(),
            arrow::util::pretty::pretty_format_batches(&[b])?
        );
    }
    Ok(())
}