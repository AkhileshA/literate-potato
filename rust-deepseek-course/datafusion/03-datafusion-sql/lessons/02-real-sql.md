# L2 — SQL beyond `SELECT *`

**Example:** `cargo run --bin df_sql`

DataFusion implements a real SQL dialect: aggregations, grouping, aliases,
`ORDER BY`, `LIMIT`, and joins. This lesson runs through the queries you'll
write every day, plus the standard way to *look* at results.

---

## 1. `GROUP BY` + aggregates + `ORDER BY` + `LIMIT`

```rust
let agg = ctx
    .sql(
        "SELECT region,
                SUM(amount) AS revenue,
                COUNT(*)    AS n_orders
         FROM sales
         GROUP BY region
         ORDER BY revenue DESC
         LIMIT 2",
    )
    .await?;
```

What's happening:

- `GROUP BY region` — one output row per distinct region.
- `SUM(amount)` / `COUNT(*)` — aggregate over each group's rows.
- `AS revenue` — aliases the column so `ORDER BY revenue` works.
- `ORDER BY ... DESC` then `LIMIT 2` — "top 2 regions by revenue".

DataFusion supports the usual aggregate family: `SUM`, `COUNT`, `AVG`,
`MIN`, `MAX`, plus more exotic ones (`ARRAY_AGG`, `MEDIAN`, `APPROX_DISTINCT`,
window functions…).

## 2. `JOIN` across two tables

```rust
let joined = ctx
    .sql(
        "SELECT s.region, s.amount, r.manager
         FROM sales s
         JOIN regions r ON s.region = r.region",
    )
    .await?;
```

- Table aliases (`s`, `r`) keep the query readable; the `s.region`
  qualification disambiguates the shared column name.
- `JOIN ... ON` supports equi-joins (multiple keys), and you also get
  `LEFT/RIGHT/FULL JOIN` and even `ASOF` and lateral joins.
- If you omit the `ON` clause, `USING(region)` works too.

DataFusion's planner picks a join algorithm (hash join for equi-joins,
nested loop otherwise) — you just write the SQL.

## 3. `WHERE` + computed expressions

```rust
let filtered = ctx
    .sql("SELECT region, amount, qty, amount / qty AS price_per_unit
          FROM sales
          WHERE amount > 80")
    .await?;
```

- `WHERE` filters **before** aggregation and projection — cheap rows are
  dropped as early as possible.
- `amount / qty` is an arithmetic expression evaluated per row; with
  integer columns the result is an integer (use `amount::DOUBLE / qty` if
  you want real division — DataFusion follows Postgres semantics).
- `AS` names the computed column.

## 4. Looking at results: `pretty_format_batches`

```rust
async fn pretty(df: &DataFrame) -> datafusion::error::Result<String> {
    let batches = df.clone().collect().await?;
    Ok(arrow::util::pretty::pretty_format_batches(&batches)?.to_string())
}
```

`pretty_format_batches` renders aligned text tables — your debugging friend
for the rest of the course. Note `df.clone()`: `DataFrame` is a cheap handle,
and `.collect()` consumes it, so clone before collecting if you want to use
the frame again.

---

## Exercises

1. Add `HAVING revenue > 150` to the aggregation query (after `GROUP BY`) —
   notice it filters *groups*, not rows.
2. Write a `LEFT JOIN` of `sales` onto `regions` and observe what `west`
   rows look like (`manager` is `NULL`).
3. (Stretch) Combine everything: top 2 regions by revenue, showing manager,
   with a `WHERE` restricting `amount > 50`.

### Solutions

1.
   ```sql
   SELECT region, SUM(amount) AS revenue, COUNT(*) AS n_orders
   FROM sales GROUP BY region HAVING SUM(amount) > 150 ORDER BY revenue DESC
   ```
2.
   ```sql
   SELECT s.region, s.amount, r.manager
   FROM sales s LEFT JOIN regions r ON s.region = r.region
   ```
   `west` has no sales rows, so those rows come from the right side with
   `NULL` amounts.
3.
   ```sql
   SELECT s.region, r.manager, SUM(s.amount) AS revenue
   FROM sales s JOIN regions r ON s.region = r.region
   WHERE s.amount > 50
   GROUP BY s.region, r.manager
   ORDER BY revenue DESC LIMIT 2
   ```

## Checkpoint

- [ ] I can write `GROUP BY` + aggregate + `ORDER BY` + `LIMIT` queries
- [ ] I can join two tables with `ON` and aliases
- [ ] I know the difference between `WHERE` and `HAVING`
- [ ] I can display results with `pretty_format_batches`
