# L1 — `Expr` trees

**Example:** `cargo run --bin df_expr`

Everything DataFusion computes is an **`Expr`** — a typed tree that describes
a computation over columns. SQL text is *parsed into* these trees; the
DataFrame API *builds* them directly. Understand expressions and you
understand the whole engine, because the optimizer rewrites them and the
physical planner evaluates them over Arrow arrays.

---

## 1. Building an `Expr` tree by hand

```rust
use datafusion::logical_expr::Expr;
use datafusion::prelude::*;

// Expr:  (price * 0.9) + 0.5
let discounted: Expr = (col("price") * lit(0.9)) + lit(0.5);
```

Read it inside-out:

- `col("price")` — a reference to a column. No data yet.
- `lit(0.9)` — a literal `Float64` constant.
- `col("price") * lit(0.9)` — a `BinaryExpr` with `Operator::Multiply`.
- `+ lit(0.5)` — another `BinaryExpr` on top: `BinaryExpr(Add, BinaryExpr(Mul, col, lit), lit)`.

Nothing has touched any data — an `Expr` is a *description*, like an AST.

## 2. Inspecting the tree

```rust
println!("expr tree:\n{discounted:?}");
```

`Debug` prints the structure (condensed in this example):

```
BinaryExpr {
    left: BinaryExpr { left: Column(price), op: Multiply, right: Literal(Float64(0.9)) },
    op: Add,
    right: Literal(Float64(0.5)),
}
```

Seeing the tree is the single best debugging tool for everything that
follows.

## 3. Using expressions in a query

```rust
let df = ctx
    .table("items")
    .await?
    .select(vec![
        col("category"),
        col("price"),
        discounted.alias("discounted"),
    ])?                      // v54: select is fallible -> ?
    .filter(col("price").gt(lit(6.0)))?;
```

- `.select` takes a `Vec<Expr>`; `alias` names the computed column.
- `.filter` takes an `Expr` that evaluates to Boolean.
- Both return `Result` in v54 — `?` again.

## 4. SQL is sugar for the same tree

```rust
let via_sql = ctx
    .sql("SELECT category, price, (price * 0.9) + 0.5 AS discounted
          FROM items WHERE price > 6.0")
    .await?;
```

The output is identical to the DataFrame-built query. DataFusion parsed your
SQL text into **exactly** the `Expr` values you built by hand above — column
references, literals, binary operators, aliases.

That's the core insight:

```
SQL string ──parser──► Expr trees ──same type──► DataFrame API calls
```

So there are three ways to express the same computation, all meeting at
`Expr`:

| Way | Example |
|-----|---------|
| SQL | `(price * 0.9) + 0.5` in a string |
| DataFrame API | `(col("price") * lit(0.9)) + lit(0.5)` |
| Raw | `Expr::BinaryExpr(...)` by hand |

---

## Exercises

1. Build `Expr`s for: `price <= 20`, `category = 'a'`, and
   `price > 10 AND category = 'a'`.
2. Use `.filter(...)` with your `AND` expression and count the rows.
3. (Stretch) Print `{:?}` of `col("price").gt(lit(6.0)).alias("p")` and
   explain why the alias is an outer node (an `Expr::Alias`), not part of
   the comparison.

### Solutions

1.
   ```rust
   let le = col("price").lt_eq(lit(20.0));
   let is_a = col("category").eq(lit("a"));
   let both = col("price").gt(lit(10.0)).and(col("category").eq(lit("a")));
   ```
2. `.filter(both.clone())?` then `.collect().await?` and print
   `num_rows()` — you should get the rows where `price > 10` and
   `category = "a"` (with the sample data: one row).
3. `Debug` shows `Alias { expr: BinaryExpr(...), name: "p" }` — the alias
   wraps the whole subtree; `select`/`sort` read the outer name, while the
   inner tree does the math.

## Checkpoint

- [ ] I can build nested `Expr` trees with `col`, `lit`, arithmetic, `.gt()`
- [ ] I can inspect a tree with `{:?}`
- [ ] I can prove SQL and the DataFrame API produce the same expressions
- [ ] I can use `alias()` on a whole subtree
