# Module 05 — PostgreSQL

## Run it

```bash
docker compose up -d          # start + seed Postgres
cargo run -p module-05-postgres
```

## What you learn

DataFusion is an **embedded engine**; you bring the data to it by implementing
or registering `TableProvider`s. For PostgreSQL we use the community crate
`datafusion-table-providers`, which ships a pool, a factory, and full
pushdown.

### Two ways to register

1. **Catalog** — `register_catalog("postgres", ...)` exposes every table as
   `postgres.<schema>.<table>`.
2. **Single table** — `PostgresTableFactory::table_provider("companies")`
   registered under any local name.

### What "federated" means

You can now write SQL that joins Postgres tables with local CSV/Parquet files in
one query. DataFusion plans the query globally and ships pieces of work to each
source.

### Pushdown — the whole point

For `SELECT name, revenue FROM companies WHERE sector = 'Software'`, DataFusion
does **not** load the entire table. It rewrites the logical plan so the
`WHERE` filter and the column projection execute *inside* Postgres, returning
only matching rows. Look at the physical plan output — you'll see a `PostgresExec`
node carrying `filters` and `projection`.

### General recipe for any SQL database

1. Open a connection pool.
2. Implement (or reuse) a `TableProvider` that turns a SQL query into batches.
3. Register it with `ctx.register_table` / `register_catalog`.
4. Optionally implement pushdown (filter/projection/aggregation) so filters run
   remotely.

Module 10 builds this recipe from scratch.

## Exercises

1. Change the connection to a different database and confirm the catalog shows
   its tables.
2. Run `EXPLAIN` on the join query and find where the join is executed (locally
   or pushed to Postgres).
3. Add a local CSV and join it against `companies` — prove you're federating
   across Postgres *and* the local filesystem in one query.

## Next

Module 06 reads from Azure Blob Storage via DataFusion's `object_store`
integration (Azurite emulator).
