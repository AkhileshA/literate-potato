# L1 — Arrays & RecordBatches

**Example:** `cargo run --bin arrow_hello`

Arrow is a **columnar** in-memory data format. Instead of storing records as
rows, it stores each *column* as its own typed, contiguous `Array`. A set of
columns that share a row count is a `RecordBatch`. This layout is the whole
point: analytics hardware (SIMD) and engines like DataFusion work on columns,
not rows.

---

## 1. Typed arrays

```rust
use arrow::array::{Int32Array, StringArray};

let ids = Int32Array::from(vec![1, 2, 3]);
let names = StringArray::from(vec!["alice", "bob", "carol"]);
```

Each array is a single column of **one fixed type**:

- `Int32Array` — 32-bit integers, one behind another in memory.
- `StringArray` — UTF-8 strings (Arrow calls this `Utf8`).
- `Float64Array`, `BooleanArray`, `Date32Array`, … — every type you'd want,
  plus nested ones (`ListArray`, `StructArray`) you'll meet in lesson 2.

By default arrays are heap-allocated (`Arc<dyn Array>` under the hood) so they
can be shared cheaply between threads and copied by pointer.

## 2. Schema: naming and typing the columns

A `RecordBatch` doesn't know its column *names* — that's the `Schema`'s job.
A schema is an ordered list of `Field`s; each field has a **name** and a
**`DataType`** (and, as you'll see, nullability):

```rust
use arrow::datatypes::{DataType, Field, Schema};
use std::sync::Arc;

let schema = Arc::new(Schema::new(vec![
    Field::new("id", DataType::Int32, false),   // false = NOT nullable
    Field::new("name", DataType::Utf8, false),  // Utf8 = string
]));
```

## 3. RecordBatch: schema + one array per column

```rust
use arrow::record_batch::RecordBatch;

let batch = RecordBatch::try_new(schema.clone(), vec![Arc::new(ids), Arc::new(names)])?;
```

`RecordBatch::try_new` **validates** that the arrays' types match the schema
(in order) and that every array has the same length — that's why it returns a
`Result`. All rows have the same columns; all columns have the same length.

```rust
println!("batch rows = {}", batch.num_rows());    // 3
println!("columns  = {}", batch.num_columns());   // 2
```

## 4. Reading values back

Columns are returned as `Arc<dyn Array>` — you don't know the concrete type
at compile time, so you **downcast**:

```rust
let col0 = batch.column(0).as_any().downcast_ref::<Int32Array>().unwrap();
println!("id[2] = {}", col0.value(2));            // 3
```

- `batch.column(i)` → `&Arc<dyn Array>`, the `i`-th column.
- `.as_any().downcast_ref::<T>()` → `Option<&T>`; `.unwrap()` when you know
  the type. (If you guess wrong, you get `None`, not a crash.)

Iterating is just a for loop over indices:

```rust
for i in 0..batch.num_rows() {
    println!("row {i}: {} -> {}", ids.value(i), names.value(i));
}
```

> **Key contrast:** in a row-oriented format (CSV, JSON) a "record" is one
> row of mixed types. In Arrow, a "record" is a slice across N columns — 
> reading `ids.value(2)` is an array index, not a row parse.

---

## Exercises

1. Add a third column (`score`, `Float64Array`) to the `arrow_hello` batch
   and print `name: score` for each row.
2. Build a `BooleanArray` from `vec![true, false, true]`, add it to the
   schema as `active`, and count how many rows are active by iterating.
3. (Stretch) What happens if you pass arrays of different lengths to
   `RecordBatch::try_new`? Try it and read the error message.

### Solutions

1.
   ```rust
   use arrow::array::{Float64Array, Int32Array, StringArray};
   use arrow::datatypes::{DataType, Field, Schema};

   let scores = Float64Array::from(vec![92.5, 88.0, 97.5]);
   let schema = Arc::new(Schema::new(vec![
       Field::new("id", DataType::Int32, false),
       Field::new("name", DataType::Utf8, false),
       Field::new("score", DataType::Float64, false),
   ]));
   let batch = RecordBatch::try_new(
       schema,
       vec![Arc::new(ids), Arc::new(names), Arc::new(scores)],
   )?;
   ```
2.
   ```rust
   let active = BooleanArray::from(vec![true, false, true]);
   // schema gets Field::new("active", DataType::Boolean, false)
   let n = (0..batch.num_rows())
       .filter(|&i| active.value(i))
       .count(); // 2
   ```
3. `RecordBatch::try_new` returns `Err(ArrowError: Invalid argument error:
   number of rows ... does not match ...)` — the batch constructor enforces
   the rectangular shape for you.

## Checkpoint

- [ ] I can build a `RecordBatch` from typed arrays and a `Schema`
- [ ] I can read values back with `downcast_ref` and index access
- [ ] I can explain why columnar layout speeds up analytics
