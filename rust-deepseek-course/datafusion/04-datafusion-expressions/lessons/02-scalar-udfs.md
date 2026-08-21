# L2 — Scalar UDFs

**Example:** `cargo run --bin df_udf`

The built-in functions cover the basics; your domain needs custom ones.
A **scalar UDF** computes one output value per input row (like `ABS` or
`CONCAT`). DataFusion calls your function with Arrow arrays — vectorized
into kernels — so a well-written UDF stays fast.

---

## 1. The `ColumnarValue` contract

In DataFusion 54 a UDF's implementation receives `&[ColumnarValue]` and
returns one `ColumnarValue`:

- `ColumnarValue::Array(ArrayRef)` — a full column (the common case).
- `ColumnarValue::Scalar(ScalarValue)` — a single value, used when the
  argument is a constant (e.g. `f(5)` in SQL). This lets the optimizer keep
  constant computations scalar — **your code must handle both**.

## 2. Writing the implementation

```rust
use datafusion::logical_expr::{ColumnarValue, create_udf};
use datafusion::logical_expr::Volatility;

let to_f = |values: &[ColumnarValue]| {
    let celsius = match &values[0] {
        ColumnarValue::Array(arr) => {
            arr.as_any().downcast_ref::<Float32Array>().unwrap().clone()
        }
        ColumnarValue::Scalar(ScalarValue::Float32(Some(v))) => {
            Float32Array::from(vec![*v])
        }
        other => {
            return Err(DataFusionError::Internal(format!("unexpected input: {other:?}")))
        }
    };
    let out = celsius.iter().map(|c| c.map(|c| c * 9.0 / 5.0 + 32.0)).collect::<Float32Array>();
    Ok(ColumnarValue::Array(Arc::new(out)))
};
```

Key moves:

- **Downcast** the incoming array to the concrete type you expect.
- **Handle the scalar case** (here by widening to a 1-element array).
- **Iterate with `Option` semantics**: `celsius.iter()` yields `Option<&f32>`
  and `c.map(...)` keeps nulls null. The result is a new array — no mutation.
- Fail with a clear `Err` on unexpected input rather than panicking.

## 3. Registering with `create_udf`

```rust
let to_f = create_udf(
    "celsius_to_fahrenheit",
    vec![DataType::Float32],      // input arg types
    DataType::Float32,            // return type
    Volatility::Immutable,        // see below
    Arc::new(to_f),               // the implementation
);
ctx.register_udf(to_f.clone());
```

Then it's just another SQL function:

```rust
let df = ctx
    .sql("SELECT city, temp_c, celsius_to_fahrenheit(temp_c) AS temp_f
          FROM measurements")
    .await?;
```

## 4. `Volatility` — a performance contract

| Volatility | Meaning | What the optimizer may do |
|------------|---------|---------------------------|
| `Immutable` | same inputs → same output, no side effects | constant-fold, reuse results across rows |
| `Stable` | same inputs → same output *at a point in time* (e.g. `now()`) | reorder-friendly |
| `Volatile` | may differ per call (e.g. `random()`) | call exactly where written |

Use `Immutable` whenever you honestly can — it unlocks constant folding
(e.g. `celsius_to_fahrenheit(20.0)` computed once at plan time).

---

## Exercises

1. Write a UDF `sq_ft_to_m2` (× 0.092903) handling `Float64` and register it.
2. Use your UDF with a **literal** argument (`sq_ft_to_m2(100.0)`) and print
   the optimized plan — can you spot constant folding?
3. (Stretch) Write a string UDF that uppercases a `StringArray` with
   `value.to_uppercase()`, keeping nulls.

### Solutions

1. Mirror `to_f`: downcast `Float64Array`, map `c * 0.092903`, wrap in
   `ColumnarValue::Array`.
2. `df.logical_plan()` still shows the call; the *physical* plan
   (`df.explain()` or `into_optimized_plan()`) may show it pre-computed
   because `Volatility::Immutable` allowed folding.
3.
   ```rust
   let up = |values: &[ColumnarValue]| {
       let arr = values[0].as_any().downcast_ref::<StringArray>().unwrap();
       let out = arr.iter().map(|s| s.map(|s| s.to_uppercase())).collect::<StringArray>();
       Ok(ColumnarValue::Array(Arc::new(out)))
   };
   ```

## Checkpoint

- [ ] I can write a closure handling `Array` and `Scalar` inputs
- [ ] I can register a UDF with `create_udf` and call it from SQL
- [ ] I can explain `Volatility` and its optimizer effects
- [ ] I can keep nulls intact while mapping arrays
