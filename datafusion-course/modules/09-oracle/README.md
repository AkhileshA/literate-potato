# Module 09 — Oracle via Arrow Flight SQL

## Run it

You need a reachable **Arrow Flight SQL** endpoint. Oracle 23ai (Free / EE)
exposes one natively; you can also test against any Flight SQL server (DuckDB,
roapi, another DataFusion instance, ...).

```bash
FLIGHT_SQL_URL=http://your-oracle:32010 \
FLIGHT_SQL_QUERY="SELECT * FROM some_table" \
cargo run -p module-09-oracle
```

## What you learn

Oracle doesn't expose data as Arrow natively in a row protocol — instead, modern
Oracle exposes an **Arrow Flight SQL** endpoint (the protocol you built in the
Arrow course, module 07). DataFusion queries it through the community
`datafusion-table-providers` `flight` provider.

### Two registration styles

1. **Programmatic** — `FlightTableFactory::open_table(url, {"flight.sql.query": sql})`.
2. **SQL DDL** — register the factory under `FLIGHT_SQL`, then:

```sql
CREATE EXTERNAL TABLE oracle_ddl
STORED AS FLIGHT_SQL
LOCATION 'http://oracle-host:32010'
OPTIONS ('flight.sql.query' 'SELECT * FROM some_table');
```

### Why Flight SQL?

- **Arrow-native** — batches are transferred in the Arrow IPC format, so there's
  no row-by-row conversion overhead (unlike JDBC/ODBC).
- **Pushdown** — the query runs *inside* Oracle; only the results cross the wire.
- **Standard** — many modern systems (DuckDB, DataFusion, InfluxDB, Spice.ai)
  speak Flight SQL, so the same client code works everywhere.

## Exercises

1. Point `FLIGHT_SQL_QUERY` at an aggregate query and confirm results.
2. Replace `oracle_data` with a join between two Oracle tables via a single
   Flight SQL query.
3. Compare pushing a `WHERE` clause into the Flight SQL query vs. filtering in
   DataFusion after the fetch.

## Next

Module 10 builds a custom `TableProvider` from scratch, with full pushdown.
