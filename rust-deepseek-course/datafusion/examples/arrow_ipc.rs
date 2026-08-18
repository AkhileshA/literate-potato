//! Unit 02 — Lesson 2: IPC (streaming / file) — near-zero-copy serialization.
//!
//! > Run: `cargo run --bin arrow_ipc`
//!
//! The Arrow *IPC* format stores arrays with fast, low-copy reads. Great for
//! passing data between processes, or for Feather/Arrow files.

use arrow::array::Int64Array;
use arrow::datatypes::{DataType, Field, Schema};
use arrow::ipc::{reader::FileReader, writer::FileWriter};
use arrow::record_batch::RecordBatch;
use std::fs::File;
use std::sync::Arc;

fn main() -> arrow::error::Result<()> {
    // A tiny RecordBatch.
    let schema = Arc::new(Schema::new(vec![Field::new(
        "amount",
        DataType::Int64,
        false,
    )]));
    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![Arc::new(Int64Array::from(vec![100, 250, 75]))],
    )?;
    println!("original:\n{}", pretty(&batch)?);

    // 1) WRITE: serialize to an IPC "file".
    let path = "/tmp/arrow_example.arrow";
    let file = File::create(path)?;
    let mut writer = FileWriter::try_new(file, &schema)?;
    writer.write(&batch)?;
    writer.finish()?;
    println!("wrote {path}");

    // 2) READ it back (file must be seekable, so a real File — good).
    let file = File::open(path)?;
    let reader = FileReader::try_new(file, None)?;
    let mut results = Vec::new();
    for maybe in reader {
        results.push(maybe?);
    }
    println!("read back {} batch(es):", results.len());
    for r in &results {
        println!("{}", pretty(r)?);
    }

    // 3) Verify round-trip equality.
    let orig = batch.column(0).as_any().downcast_ref::<Int64Array>().unwrap();
    let got = results[0].column(0).as_any().downcast_ref::<Int64Array>().unwrap();
    assert_eq!(orig, got);
    println!("round-trip equal ✓");
    Ok(())
}

fn pretty(batch: &RecordBatch) -> arrow::error::Result<String> {
    Ok(arrow::util::pretty::pretty_format_batches(&[batch.clone()])?.to_string())
}