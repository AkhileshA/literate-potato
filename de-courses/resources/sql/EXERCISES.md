# SQL Exercise Set

Use `schema.sql` and generated data. Solve in PostgreSQL first; port relevant queries to Oracle and Spark SQL, documenting semantic differences.

1. Return the latest version of each order with deterministic tie-breaking.
2. Compute daily paid revenue by currency, excluding orders later refunded.
3. Compute rolling seven-day revenue and compare `ROWS` with `RANGE` semantics.
4. Sessionize `order_events` with a 30-minute inactivity gap.
5. Identify duplicate event IDs and semantic duplicates with different IDs.
6. Find customers whose first paid order occurred within seven days of signup.
7. Build SCD Type 2 customer status intervals using `valid_from`/`valid_to`.
8. Reconcile an expected key/hash table with actual output as missing, unexpected, or changed.
9. Find the top three customers per month and currency using window functions.
10. Demonstrate how a `LEFT JOIN` accidentally becomes an inner join when a right-side predicate is placed in `WHERE`.
11. Show three-valued logic surprises with `NOT IN` and NULL; repair with `NOT EXISTS`.
12. Design and measure indexes for point lookup, customer history, broad date scan, and JSON attribute search.
13. Produce plans before/after `ANALYZE`; compare estimated and actual rows.
14. Reproduce a deadlock with two sessions, then impose a stable lock order.
15. Write a replay-safe merge/upsert from a staging table and prove repeated execution is stable.

For each performance problem record dataset size/distribution, query, plan, timings, buffers/bytes, change, correctness check, and conclusion.

