# L3 — The DataFrame API

**Example:** `cargo run --bin df_dataframe`

SQL strings are convenient but untyped. The **DataFrame API** is the
programmatic alternative: chainable methods that build the same `Expr` trees
the SQL parser produces — but checked by the compiler and composable from
Rust values.

---

## 1. Chainable, typed operations

```rust
let df = ctx
    .sql("SELECT * FROM students")
    .await?
    .filter(col("score").gt(lit(85)))?                     // WHERE score > 85
    .select(vec![
        col("name"),
        (col("score") * lit(2)).alias("double_score"),     // alias wraps the WHOLE expr
    ])?
    .sort(vec![col("score").sort(false, false)])?          // ORDER BY score DESC
    .limit(0, Some(2))?;                                   // LIMIT 2
```

Reading the chain:

- `col("score")` — a reference to a column.
- `lit(85)` — a literal value. `col(...).gt(...)` builds `score > 85`.
- `(col("score") * lit(2))` — arithmetic on expressions; it stays an `Expr`
  until executed.
- `.alias("double_score")` — note it aliases the **whole expression**,
  not just the last operand.
- `.sort(vec![col("score").sort(false, false)])` — per-column sort options
  (first bool = ascending? `false` here; second = nulls first?).
- `.limit(offset, limit)` — offset then count.

**Gotcha (DataFusion v54):** `.filter` and `.select` return `Result`, so they
need `?` — easy to forget and the compiler will remind you.

## 2. Inspect the plan

```rust
println!("dataframe plan:\n{}", df.logical_plan().display_indent());
```

Because every method *plans* (nothing executes until `collect()`), you can
see the exact tree — the same `LogicalPlan` the SQL path produced:

```
Limit: skip=0, fetch=2
  Sort: score DESC
    Projection: students.name, students.score * Int64(2) AS double_score
      Filter: students.score > Int64(85)
        TableScan: students
```

## 3. SQL and the DataFrame API are the same engine

```
ctx.sql("SELECT name FROM students WHERE score > 85")
          │  parse
          ▼
          └──► same LogicalPlan ◄── df.filter(...).select(...)
```

Differences in practice:

| | SQL | DataFrame API |
|--|-----|---------------|
| Where expressions come from | text you can't check | `Expr`s built in Rust |
| Dynamic values | string formatting (careful!) | `lit(variable)` typed |
| Compile-time checks | none | column/type errors caught early |

The DataFrame API is how you build a query from **runtime values** safely —
no string interpolation into SQL.

---

## Exercises

1. Add `.filter(col("name").not_like("%a%"))` to the chain and count rows.
2. Replace the final `.limit` with `.limit(1, Some(2))` (offset 1) and
   explain which rows you get.
3. (Stretch) Build the whole pipeline from `ctx.table("students")` instead
   of `ctx.sql(...)`.

### Solutions

1. Add before `.select(...)`. The `%a%` pattern excludes `ada`/`alan`/
   `grace`? — only names with `a` anywhere; run it to see.
2. Skips the first row after sorting (the top scorer) and takes rows 2–3.
3. `ctx.table("students").await?` returns a `DataFrame`; every other call in
   the chain is identical.

## Checkpoint

- [ ] I can build filter/select/sort/limit chains with `col`/`lit`
- [ ] I remember the v54 `?` on `.filter`/`.select`
- [ ] I can print and read a `logical_plan` tree
- [ ] I can choose between SQL and the DataFrame API for a given query
