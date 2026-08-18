//! Unit 01 — Lesson 2: builders, nullability & other types.
//!
//! > Run: `cargo run --bin arrow_builders`
//!
//! For real data you usually *build* arrays a value at a time, including
//! nulls. Builders also handle nested/mixed types more naturally.

use arrow::array::{
    Array, BooleanBuilder, Int64Builder, StringBuilder, StructBuilder,
};
use arrow::datatypes::{DataType, Field, Schema};
use std::sync::Arc;

fn main() {
    // --- Scalar builders ------------------------------------------------
    let mut nums = Int64Builder::new();
    nums.append_value(10);
    nums.append_null();           // a missing value
    nums.append_value(30);
    let arr = nums.finish();
    println!("nums (with null): {arr:?}");
    println!("null count: {}", arr.null_count());

    let mut flags = BooleanBuilder::new();
    flags.append_value(true);
    flags.append_value(false);
    flags.append_null();
    let flags_arr = flags.finish();
    println!("flags: {flags_arr:?}");

    let mut names = StringBuilder::new();
    names.append_value("alice");
    names.append_value("bob");
    names.append_null();
    let names_arr = names.finish();
    println!("names: {names_arr:?}");

    // --- Nested: struct --------------------------------------------------
    let mut struct_builder = StructBuilder::from_fields(
        vec![
            Field::new("x", DataType::Float64, false),
            Field::new("tag", DataType::Utf8, true),
        ],
        0,
    );
    // Push the two child fields in lock-step, then finish the row.
    struct_builder
        .field_builder::<arrow::array::Float64Builder>(0)
        .unwrap()
        .append_value(1.5);
    struct_builder
        .field_builder::<StringBuilder>(1)
        .unwrap()
        .append_value("a");
    struct_builder.append(true); // the struct row is valid

    let struct_arr = struct_builder.finish();
    println!("struct row: {struct_arr:?}");

    // Build a RecordBatch from these.
    let schema = Arc::new(Schema::new(vec![
        Field::new("nums", DataType::Int64, true),
        Field::new("names", DataType::Utf8, true),
    ]));
    let batch = arrow::record_batch::RecordBatch::try_new(
        schema,
        vec![Arc::new(arr) as _, Arc::new(names_arr) as _],
    )
    .unwrap();
    println!(
        "batch:\n{}",
        arrow::util::pretty::pretty_format_batches(&[batch.clone()]).unwrap()
    );

    // Also show the boolean and struct arrays we built along the way.
    let _ = (&flags_arr, &struct_arr);
}