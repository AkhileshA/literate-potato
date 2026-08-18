//! Unit 01 — Lesson 1: arrays, record batches, the core Arrow data model.
//!
//! > Run: `cargo run --bin arrow_hello`
//!
//! Arrow is a *columnar* in-memory data format. Data lives in typed,
//! contiguous `Array`s; a row-of-columns is a `RecordBatch`.

use arrow::array::{Int32Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use std::sync::Arc;

fn main() -> arrow::error::Result<()> {
    // 1) Build two typed columns. Arrow arrays are heap-backed by default.
    let ids = Int32Array::from(vec![1, 2, 3]);
    let names = StringArray::from(vec!["alice", "bob", "carol"]);

    // 2) Describe the columns as a Schema (name -> DataType).
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int32, false),      // not nullable
        Field::new("name", DataType::Utf8, false),     // Utf8 = &str
    ]));

    // 3) A RecordBatch = schema + one array per column (columnar layout).
    let batch = RecordBatch::try_new(schema.clone(), vec![Arc::new(ids), Arc::new(names)])?;

    println!("schema:\n{schema}\n");
    println!("batch rows = {}", batch.num_rows());
    println!("columns  = {}", batch.num_columns());
    println!("schema  = {}", batch.schema());

    // 4) Pull a single array back out and look at a value.
    let col0 = batch.column(0).as_any().downcast_ref::<Int32Array>().unwrap();
    println!("id[2] = {}", col0.value(2));

    // 5) Iterate: print each "id: name".
    let ids = batch.column(0).as_any().downcast_ref::<Int32Array>().unwrap();
    let names = batch.column(1).as_any().downcast_ref::<StringArray>().unwrap();
    for i in 0..batch.num_rows() {
        println!("row {i}: {} -> {}", ids.value(i), names.value(i));
    }
    Ok(())
}