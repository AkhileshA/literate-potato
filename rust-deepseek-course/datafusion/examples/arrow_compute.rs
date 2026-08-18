//! Unit 02 — Lesson 1: compute kernels (vectorized operations).
//!
//! > Run: `cargo run --bin arrow_compute`
//!
//! Kernels process *whole columns* at once, typically SIMD-parallelized.
//! Since arrow 58, arithmetic/comparison kernels take `&dyn Datum`, so you
//! can pass arrays *or* scalars.

use arrow::array::{Int32Array, Scalar, StringArray};
use arrow::compute::kernels::cmp::gt;
use arrow::compute::kernels::numeric::add;
use arrow::compute::{cast, filter, sort, take};
use arrow::datatypes::DataType;

fn main() -> arrow::error::Result<()> {
    let a = Int32Array::from(vec![1, 2, 3]);
    let b = Int32Array::from(vec![10, 20, 30]);

    // add: element-wise + (any Datum: array or scalar)
    let sum = add(&a, &b)?;
    println!("add: {sum:?}");
    let plus_one = add(&a, &Scalar::new(Int32Array::from(vec![1])))?; // scalar Datum
    println!("add scalar: {plus_one:?}");

    // compare + filter: keep rows where a > 2
    let gt2 = gt(&a, &Scalar::new(Int32Array::from(vec![2])))?;
    let kept = filter(&a, &gt2)?;
    println!("a > 2: {kept:?}");

    // cast: change DataType
    let floats = cast(&a, &DataType::Float64)?;
    println!("cast f64: {floats:?}");

    // sort
    let unsorted = Int32Array::from(vec![3, 1, 2]);
    let sorted = sort(&unsorted, None)?;
    println!("sorted: {sorted:?}");

    // take: gather rows [2, 0]
    let gathered = take(&a, &Int32Array::from(vec![2, 0]), None)?;
    println!("take(rows [2,0]): {gathered:?}");

    // string column, for the stringy kernels
    let words = StringArray::from(vec!["red", "green", "red", "blue"]);
    println!("string col: {words:?}");

    Ok(())
}