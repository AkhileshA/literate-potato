# L2 — PostgreSQL → DataFusion

**Example:** `cargo run --bin df_postgres` (needs Postgres on `localhost:5432`)

Query PostgreSQL with `tokio-postgres`, map rows to Arrow columns, register
the result as a DataFusion table, and analyze with SQL. This is the
**extract → convert → load (into memory)** pattern — simple, robust, and
surprisingly effective for analytical workloads on modest data.

---

## 1. Connect

```rust
let (client, connection) = tokio_postgres::connect(DSN, tokio_postgres::NoTls).await?;
tokio::spawn(async move {
    if let Err(e) = connection.await {
        eprintln!("postgres connection closed: {e}");
    }
});
```

`tokio-postgres` splits the connection in two: a `Client` for queries and a
background task driving the socket. **Always spawn the `connection` future** —
it must run or the client silently stops working.

`DSN` here is `host=localhost user=postgres password=postgres dbname=postgres`
— matching the unit's `docker-compose.yml`.

## 2. Seed (idempotent)

```rust
client.batch_execute(
    "CREATE TABLE IF NOT EXISTS products (
         id     BIGINT PRIMARY KEY,
         name   TEXT NOT NULL,
         price  DOUBLE PRECISION NOT NULL
     );",
).await?;

client.batch_execute(
    "INSERT INTO products (id, name, price) VALUES
         (1, 'keyboard', 49.99), (2, 'mouse', 24.50), ...
     ON CONFLICT (id) DO NOTHING;",
).await?;
```

`CREATE TABLE IF NOT EXISTS` + `ON CONFLICT DO NOTHING` makes re-runs safe.

## 3. Fetch rows → Arrow columns

```rust
let rows = client
    .query("SELECT id, name, price FROM products ORDER BY id", &[])
    .await?;

let ids: Int64Array = rows.iter().map(|r| r.get::<_, i64>(0)).collect();
let names: StringArray = rows.iter().map(|r| Some(r.get::<_, &str>(1))).collect();
let prices: Float64Array = rows.iter().map(|r| r.get::<_, f64>(2)).collect();
```

Two details:

- `row.get::<T, _>(index)` is the **typed accessor** — the Rust type is the
  cast, and wrong types are a compile error.
- `&str` columns need `Some(...)` so `collect()` builds a `StringArray`
  (whose items are `Option<&str>`).

## 4. Register + analyze

```rust
let ctx = SessionContext::new();
ctx.register_batch("products", batch)?;

let df = ctx
    .sql("SELECT name, price,
                 ROUND(price * 1.2, 2) AS price_with_vat
          FROM products
          WHERE price > 20
          ORDER BY price DESC")
    .await?;
```

The analytical query (`ROUND`, computed columns, filter, order) runs in
DataFusion — not Postgres. Postgres did the fetch; DataFusion did the math.

## When to use this vs a `TableProvider`

| Approach | Pushdown | Latency per query | Best for |
|----------|----------|-------------------|----------|
| Fetch-then-query (this lesson) | none — full fetch | one round trip | batch analysis of modest data, demos, pivots |
| `datafusion-postgres` `TableProvider` | filters/joins pushed into Postgres | per-query | interactive SQL over live data |

The example's production note: look at the `datafusion-postgres` crate for
predicate pushdown into Postgres.

---

## Exercises

1. Add a `qty INTEGER` column (with seed values) and query
   `SUM(price * qty)` as `inventory_value`.
2. Query with a `WHERE` in *Postgres* (the `client.query` call) — then apply
   a second filter in DataFusion SQL. Confirm both work.
3. (Stretch) Replace `batch_execute` seeding with a `datafusion` Parquet file
   as the source of truth, keeping the Postgres fetch for one table.

### Solutions

1. Extend `CREATE TABLE`, the `INSERT`, the `SELECT` list, and the map line:
   `let qtys: Int32Array = rows.iter().map(|r| r.get::<_, i32>(3)).collect();`.
2.
   ```rust
   let rows = client.query("SELECT id, name, price FROM products WHERE price > 20", &[]).await?;
   // then in SQL: WHERE name LIKE '%mo%'
   ```
3. Write the batch to Parquet (unit 02 lesson 3) and
   `ctx.register_parquet("products", "/tmp/products.parquet", ParquetReadOptions::default())`.

## Checkpoint

- [ ] I can connect with `tokio-postgres` and spawn the connection task
- [ ] I can fetch rows and map them to Arrow columns with `get::<T, _>`
- [ ] I can register the batch and run analytical SQL in DataFusion
- [ ] I can decide between fetch-then-query and a pushdown `TableProvider`
