//! Unit 01 — Lesson 3: schemas, metadata & the memory layout.
//!
//! > Run: `cargo run --bin arrow_schema`
//!
//! A `Schema` is the contract for your data. Field metadata and the classic
//! Arrow *buffer layout* (validity bitmap + data buffers) matter for interop
//! and performance.

use arrow::datatypes::{DataType, Field, Schema};
use arrow::ipc::writer::IpcWriteOptions;
use std::collections::HashMap;

fn main() {
    // --- Schema with field metadata & schema-level metadata --------------
    let mut meta = HashMap::new();
    meta.insert("unit".to_string(), "C".to_string());

    let field = Field::new("temp", DataType::Float64, false).with_metadata(meta);
    let schema = Schema::new_with_metadata(
        vec![
            field,
            Field::new("city", DataType::Utf8, true),
            Field::new("day", DataType::Date32, false),
        ],
        HashMap::from([("source".into(), "sensor".into())]),
    );

    println!("schema metadata: {:#?}", schema.metadata());
    println!("field 0 metadata: {:#?}", schema.field_with_name("temp").unwrap().metadata());
    println!("has city? {} / has temp? {}", schema.index_of("city").is_ok(), schema.index_of("temp").is_ok());

    let _ = DataType::Float64; // keep DataType referenced
    let _ = IpcWriteOptions::default(); // IpcWriteOptions is used in a later lesson; referenced for layout note
}

// A short in-place description of the buffer layout behind an Int32Array:
//
//   Int32Array  [ 1, 2, null, 4 ]
//
//   validity bitmap (1 bit per slot)   data buffer (4 bytes * len)
//   ┌─┬─┬─┬─┐                          ┌────┬────┬────┬────┐
//   │1│1│0│1│                          │ 1  │ 2  │ 0  │ 4  │  (null slot = 0)
//   └─┴─┴─┴─┘                          └────┴────┴────┴────┘
//
// This contiguous, typed layout is what makes SIMD-friendly columnar
// processing possible — and why Arrow/DataFusion are fast at analytics.