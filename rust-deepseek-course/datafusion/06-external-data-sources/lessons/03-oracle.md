# L3 — Oracle → DataFusion

**Example:** `cargo run --bin df_oracle` (needs Oracle on `localhost:1521`)

Same pattern as Postgres — but Oracle's Rust driver (`oracle` crate) is
**synchronous**, talking to the DB through Oracle's ODPI-C library. The trick
is wrapping the blocking work in `tokio::task::spawn_blocking` so it composes
with DataFusion's async world.

---

## 1. Why `spawn_blocking`

DataFusion is async. If you run a blocking Oracle call on the async runtime
thread, you stall *everything* on that thread — a classic footgun. The fix:

```rust
let rows: Vec<(i64, String, f64)> =
    tokio::task::spawn_blocking(|| -> std::result::Result<_, String> {
        // ... synchronous Oracle work ...
    })
    .await            // join the blocking task
    .map_err(...)?    // spawn/join errors
    .map_err(...)?;   // our String error, converted
```

`spawn_blocking` runs the closure on a dedicated blocking thread pool;
`.await` gets you the `Result` when it's done. The two `.map_err`s handle
the two failure layers: the join itself, and your own `Err(String)`.

## 2. Connect + seed (Oracle idioms)

```rust
let conn = oracle::Connection::connect("scott", "tiger", "localhost:1521/FREEPDB1")?;
```

`oracle 0.6` connects with `(username, password, connect_string)` — no `Auth`
type. The unit's `docker-compose.yml` runs Oracle Free (23c) with exactly
this user/service.

Oracle has no `CREATE TABLE IF NOT EXISTS` — the example uses the classic
idempotent drop pattern:

```rust
conn.execute("BEGIN EXECUTE IMMEDIATE 'DROP TABLE products';
              EXCEPTION WHEN OTHERS THEN NULL; END;", &[])?;
conn.execute("CREATE TABLE products (
                 id    NUMBER(10) PRIMARY KEY,
                 name  VARCHAR2(50) NOT NULL,
                 price NUMBER(10,2) NOT NULL
             )", &[])?;
conn.execute("INSERT INTO products (id, name, price) VALUES
                 (1, 'keyboard', 49.99), (2, 'mouse', 24.50),
                 (3, 'monitor', 199.00), (4, 'cable', 9.99)", &[])?;
```

The `BEGIN ... EXCEPTION WHEN OTHERS THEN NULL; END;` block drops the table
if it exists and ignores the error otherwise.

## 3. Query into Rust types

```rust
let rows = conn
    .query_as::<(i64, String, f64)>(
        "SELECT id, name, price FROM products ORDER BY id",
        &[],
    )?;
rows.collect::<std::result::Result<Vec<_>, _>>()?
```

`query_as` maps each row into a Rust tuple via `FromSql` — here
`NUMBER(10) → i64`, `VARCHAR2 → String`, `NUMBER(10,2) → f64`. The iterator
collects into `Result<Vec<_>>`, and the error propagates out of the blocking
closure as a `String`.

## 4. The rest is identical

```rust
// rows → Arrow columns (same map().collect() as Postgres)
let ids: Int64Array = rows.iter().map(|(id, _, _)| *id).collect();
let names: StringArray = rows.iter().map(|(_, name, _)| Some(name.as_str())).collect();
let prices: Float64Array = rows.iter().map(|(_, _, price)| *price).collect();

// register + analyze — byte-for-byte the same as df_postgres
let ctx = SessionContext::new();
ctx.register_batch("products", batch)?;
let df = ctx.sql("SELECT name, price, price * 0.8 AS sale_price
                  FROM products WHERE price > 20 ORDER BY sale_price DESC").await?;
```

That's the lesson's payoff: **after the fetch, every source looks identical**.
Kafka, Postgres, Oracle — all become `RecordBatch`es, all queried the same
way. The pipeline is

```
External source ──query──► rows ──map──► Arrow columns ──register──► DataFrame ──SQL──► results
```

---

## Exercises

1. Add a `qty NUMBER(5)` column, seed it, and add it to `query_as`'s tuple —
   watch the `FromSql` tuple grow.
2. Move the DDL/seed out of the blocking closure into a second
   `spawn_blocking` call and explain the ordering guarantee.
3. (Stretch) Print how many rows were fetched *inside* the closure and return
   `(rows, count)` from `spawn_blocking` instead of `rows`.

### Solutions

1. `query_as::<(i64, String, f64, i32)>` with `SELECT id, name, price, qty`,
   then `let qtys: Int32Array = rows.iter().map(|(_, _, _, q)| *q).collect();`.
2. Both closures run on the blocking pool; since you `.await` the first
   before spawning the second, the table exists before the insert — ordering
   is guaranteed by your awaits, not by the pool.
3. Return `(rows, rows.len())` from the closure; destructure after the
   second `.map_err`.

## Checkpoint

- [ ] I can wrap synchronous Oracle work in `spawn_blocking`
- [ ] I can connect with `(user, password, connect_string)` and handle the two error layers
- [ ] I can use `query_as::<(i64, String, f64)>` for typed rows
- [ ] I can explain why the DataFusion side is identical across sources
