# L1 — Compute kernels

**Example:** `cargo run --bin arrow_compute`

Now that you have columns, you need to *do things* to them. Arrow's
**compute kernels** operate on **whole arrays at once** — no loops over rows
in your code, and the underlying implementation is SIMD-vectorized. This is
vectorization, the same trick engines like DataFusion rely on.

---

## 1. Arithmetic: `add`

```rust
use arrow::compute::kernels::numeric::add;
use arrow::compute::kernels::cmp::gt;
use arrow::array::{Int32Array, Scalar};

let a = Int32Array::from(vec![1, 2, 3]);
let b = Int32Array::from(vec![10, 20, 30]);

let sum = add(&a, &b)?;              // [11, 22, 33]
```

**Arrow 58 note:** kernels take `&dyn Datum`, so either argument can be an
array *or a scalar*:

```rust
let plus_one = add(&a, &Scalar::new(Int32Array::from(vec![1])))?;  // [2, 3, 4]
```

That means one code path handles `col + col` and `col + 5` — the engine can
even keep the result as a scalar when *both* inputs are scalars.

## 2. Comparisons + `filter`

Comparisons produce a `BooleanArray` mask; `filter` keeps the rows where the
mask is true:

```rust
let gt2 = gt(&a, &Scalar::new(Int32Array::from(vec![2])))?;   // [false, false, true]
let kept = filter(&a, &gt2)?;                                  // [3]
```

This composition — *compute a mask, then gather with it* — is the core idiom
of vectorized execution:

```
array  →  comparison kernel  →  BooleanArray mask  →  filter  →  kept rows
```

## 3. `cast`: change the data type

```rust
use arrow::compute::cast;
let floats = cast(&a, &DataType::Float64)?;   // [1.0, 2.0, 3.0] as Float64Array
```

`cast` converts element-wise between types (Int32→Float64, Utf8→Int32, …)
and fails only when a conversion is genuinely impossible — the error is a
`Result`, so invalid casts never silently corrupt data.

## 4. `sort` and `take`

```rust
use arrow::compute::{sort, take};

let sorted = sort(&unsorted, None)?;                              // ascending
let gathered = take(&a, &Int32Array::from(vec![2, 0]), None)?;    // [3, 1]
```

- `sort(array, None)` — full sort, `None` means ascending with nulls last
  (there are options for order, null placement, and limits).
- `take` — the *gather* primitive: give it an index array and it reorders
  the data. `sort` is literally implemented on top of it; joins and filters
  are too.

String columns work with the same kernels — comparisons, filters, sorting
apply to `StringArray` unchanged:

```rust
let words = StringArray::from(vec!["red", "green", "red", "blue"]);
```

---

## Exercises

1. Compose `filter` + `add`: filter `b` to keep rows where `a > 1`.
2. Sort `["banana", "apple", "cherry"]` descending and print the result.
3. (Stretch) Use `take` to reverse an array (build the index array yourself).

### Solutions

1.
   ```rust
   let mask = gt(&a, &Scalar::new(Int32Array::from(vec![1])))?;  // [f,t,t]
   let kept_b = filter(&b, &mask)?;                              // [20, 30]
   ```
2.
   ```rust
   let mut words = StringArray::from(vec!["banana", "apple", "cherry"]);
   let sorted = sort(&words, Some(SortOptions::default().with_descending(true)))?;
   println!("{sorted:?}");  // ["cherry", "banana", "apple"]
   ```
3.
   ```rust
   let n = a.len();
   let idx: Int32Array = (0..n).rev().map(|i| i as i32).collect();
   let reversed = take(&a, &idx, None)?;
   ```

## Checkpoint

- [ ] I can add arrays and arrays-with-scalars using the `Datum` API
- [ ] I can compute a mask with `gt` and apply it with `filter`
- [ ] I can `cast`, `sort`, and `take` arrays
- [ ] I understand that kernels process whole columns, not rows
