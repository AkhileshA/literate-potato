# L2 — Builders & nullability

**Example:** `cargo run --bin arrow_builders`

Arrays from `Vec` literals are fine for demos, but real data arrives a row at
a time (parsing files, streaming, API responses). **Builders** let you append
values one by one — including explicit **nulls** — and are also the natural
way to construct nested types like structs.

---

## 1. Scalar builders

```rust
use arrow::array::{BooleanBuilder, Int64Builder, StringBuilder};

let mut nums = Int64Builder::new();
nums.append_value(10);
nums.append_null();          // a missing value
nums.append_value(30);
let arr = nums.finish();     // -> Int64Array
println!("null count: {}", arr.null_count());   // 1
```

The pattern is always the same: **create → append → finish**. `finish()`
freezes the builder into an immutable `Array`.

Strings and booleans work identically:

```rust
let mut names = StringBuilder::new();
names.append_value("alice");
names.append_value("bob");
names.append_null();
```

## 2. Nullability: a first-class concept

In Arrow a missing value is **not** a sentinel (no `-1`, no `NaN`, no empty
string) — every slot has a *validity bitmap* (1 bit per row) saying whether
the slot holds a value. That's why:

- `null_count()` is cheap to answer.
- filters/aggregations can ignore nulls precisely, per the SQL semantics.
- a null costs **1 bit**, not a placeholder value that could collide with
  real data.

```rust
let flags_arr = flags.finish();  // [true, false, null]
```

Printing an array shows the nulls explicitly, e.g. `[10, null, 30]`.

## 3. Nested types: `StructBuilder`

A struct column is several child columns *in lock-step* — one child field per
sub-field. You push a value into each child, then mark the row valid:

```rust
use arrow::array::StructBuilder;

let mut sb = StructBuilder::from_fields(
    vec![
        Field::new("x", DataType::Float64, false),
        Field::new("tag", DataType::Utf8, true),   // nullable child
    ],
    0,
);
sb.field_builder::<arrow::array::Float64Builder>(0).unwrap().append_value(1.5);
sb.field_builder::<StringBuilder>(1).unwrap().append_value("a");
sb.append(true);   // the struct row itself is valid
let struct_arr = sb.finish();
```

Notes:

- `field_builder::<T>(i)` gets the `i`-th child builder, downcast to `T`.
- `sb.append(true/false)` marks whether the *struct row* is valid — a row can
  be null even when children hold values.
- The children are appended **in lock-step**: `x` and `tag` slot 0 both
  belong to struct row 0.

## 4. Putting it together: a batch with nulls

```rust
let batch = RecordBatch::try_new(
    schema,
    vec![Arc::new(arr) as _, Arc::new(names_arr) as _],
)?;
println!("{}", arrow::util::pretty::pretty_format_batches(&[batch.clone()])?);
```

`pretty_format_batches` prints an aligned table — nulls show as blank cells.
This is your standard "look at my data" tool for the rest of the course.

---

## Exercises

1. Use an `Int64Builder` to build `[1, null, 3, null, 5]` and print the
   non-null values with `arr.iter().flatten()`.
2. Add a `Date32Builder` column to the batch: `[2026-08-07, null, 2026-08-09]`
   (hint: `Date32` is days since epoch — `arrow::datatypes::Date32` wraps an
   `i32`).
3. (Stretch) Build a `StructBuilder` with three children, append two rows,
   and make the second struct row null — then print it.

### Solutions

1.
   ```rust
   let mut b = Int64Builder::new();
   for v in [Some(1), None, Some(3), None, Some(5)] {
       match v { Some(x) => b.append_value(x), None => b.append_null() }
   }
   let arr = b.finish();
   for v in arr.iter().flatten() { println!("{v}"); }   // 1, 3, 5
   ```
2.
   ```rust
   use arrow::array::Date32Builder;
   let mut d = Date32Builder::new();
   d.append_value(Date32::new(20671)); // 2026-08-07 (approx; compute from epoch)
   d.append_null();
   d.append_value(Date32::new(20673));
   ```
3. Append children for both rows, call `append(true)` then `append(false)`;
   `finish()` produces a 2-row struct with one null row.

## Checkpoint

- [ ] I can build arrays with `*Builder` and `finish()`
- [ ] I can append nulls and read `null_count()`
- [ ] I can explain the validity-bitmap approach and why it beats sentinels
- [ ] I can build a `StructBuilder` with multiple child fields
