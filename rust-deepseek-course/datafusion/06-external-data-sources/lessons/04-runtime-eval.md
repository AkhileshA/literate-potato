# L4 — "Python-eval" for DataFrames

**Example:** `cargo run --bin df_eval` (no services needed)

Sometimes you don't know *what* to compute until runtime — the function body
arrives as a **string** from an API request, a config file, or a user. This
lesson builds the DataFusion equivalent of `df.eval("x * 2")` from Python
dataframe libraries, plus two related patterns: a late-bound registry and
runtime UDF registration.

All three share the same contract: `DataFrame` in, `DataFrame` out.

---

## 1. `eval_expr` — the core `eval()`

```rust
fn eval_expr(
    ctx: &SessionContext,
    df: &DataFrame,
    sql: &str,
    out_name: &str,
) -> datafusion::error::Result<DataFrame> {
    // 1. Parse the string into a logical Expr, resolving columns against
    //    the DataFrame's schema (unknown columns / bad syntax → Err).
    let expr = ctx.state().create_logical_expr(sql, df.schema())?;
    // 2. Append it as a new column — DataFrame in, DataFrame out.
    df.clone().with_column(out_name, expr)
}
```

Two lines, two powers:

- `create_logical_expr(sql, df.schema())` — parses an **arbitrary string**
  into an `Expr`, type-checked against the DataFrame's schema. Unknown
  columns and syntax errors surface as `Err`s.
- `with_column(name, expr)` — appends the computed column, returning a new
  `DataFrame`.

```rust
let revenue = eval_expr(&ctx, &df, "qty * price", "revenue")?;

// Garbage is rejected cleanly — no crash, no unsafe:
match eval_expr(&ctx, &df, "qty ** price", "nope") {
    Err(e) => println!("bad expression rejected cleanly: {e:?}"),
    _ => panic!("unexpected: invalid SQL parsed"),
}
```

This is the whole "eval" superpower: **your users' expressions are data**, and
DataFusion validates them before they ever touch a row.

## 2. Late-bound registry: functions you only meet at runtime

You may not know which function a request wants until it arrives. Store
bodies as strings, resolve on demand:

```rust
let mut registry: HashMap<String, String> = HashMap::new();
registry.insert("total_value".into(), "SUM(qty * price)".into());

let user_requested = "total_value";        // e.g. an API query parameter
if let Some(body) = registry.get(user_requested) {
    let sql = format!("SELECT {body} AS result FROM inventory");
    let out = ctx.sql(&sql).await?;
    // prints: registry['total_value'] = 'SUM(qty * price)' -> one row
}
```

Because the body is a full SQL *expression*, you can slot it into a query
string. The registry is just a `HashMap<String, String>` — in a real system
it's a database table or config service.

## 3. Runtime UDF registration

Users can also *name* a function with a body you register on the fly:

```rust
async fn register_custom_functions(ctx: &SessionContext) -> datafusion::error::Result<()> {
    let markup = create_udf(
        "markup",
        vec![DataType::Float64],
        DataType::Float64,
        Volatility::Immutable,
        Arc::new(|values: &[ColumnarValue]| {
            let base: Float64Array = match &values[0] {
                ColumnarValue::Array(a) =>
                    a.as_any().downcast_ref::<Float64Array>().unwrap().clone(),
                ColumnarValue::Scalar(s) =>
                    s.to_array_of_size(1)?.as_any().downcast_ref::<Float64Array>().unwrap().clone(),
            };
            let doubled = base.iter().map(|v| v.map(|x| x * 2.0)).collect::<Float64Array>();
            Ok(ColumnarValue::Array(Arc::new(doubled)))
        }),
    );
    ctx.register_udf(markup);
    Ok(())
}
```

A new wrinkle vs unit 04's UDF: `ScalarValue::to_array_of_size(1)` widens a
scalar input into a 1-element array — a tidy way to handle the
`ColumnarValue::Scalar` arm.

Then both SQL and `eval_expr` can use it:

```rust
let df2 = ctx.sql("SELECT name, markup(qty * price) AS marked_up FROM inventory").await?;
let with_markup = eval_expr(&ctx, &df, "markup(price) + 0.10", "priced")?;
```

`eval` composes: column refs + UDFs + literals, all in one runtime string.

## 4. The three patterns, side by side

| Pattern | Trigger | What's late-bound |
|---------|---------|-------------------|
| `eval_expr` | expression string | the expression itself |
| Registry | function name | the expression *behind* a name |
| Runtime UDF | name + behavior | the *implementation* |

All stay inside `Result<DataFrame>` — the engine guarantees any invalid
input fails loudly before touching data.

---

## Exercises

1. `eval_expr(&ctx, &df, "qty * price", "revenue")` twice — once with a bad
   column name (`"qtty * price"`). Confirm the error message names the
   column.
2. Register a second runtime UDF `tax(rate)` that multiplies by a *captured*
   rate value, and call it via `eval_expr`.
3. (Stretch) Make the registry values support *whole queries* (bodies
   containing `FROM`), executing them with `ctx.sql` and checking that
   `create_logical_expr` still handles the plain-expression case.

### Solutions

1. `create_logical_expr` fails with an error naming the unresolved column —
   e.g. "column 'qtty' not found in schema" — before any execution.
2. Capture the rate in the closure:
   ```rust
   let rate = 0.15_f64;
   let tax = create_udf("tax", vec![DataType::Float64], DataType::Float64,
       Volatility::Immutable, Arc::new(move |values| { /* multiply by rate */ }));
   ctx.register_udf(tax);
   let df3 = eval_expr(&ctx, &df, "tax(price)", "taxed")?;
   ```
3. Match on the body: if it contains `SELECT`/`FROM`, `ctx.sql(body)`; else
   use `eval_expr`. Both paths return a `DataFrame`.

## Checkpoint

- [ ] I can implement `eval()` with `create_logical_expr` + `with_column`
- [ ] I can build a late-bound registry of named expression strings
- [ ] I can register runtime UDFs and call them from SQL and eval
- [ ] I know that invalid inputs fail as `Err` before any data work
