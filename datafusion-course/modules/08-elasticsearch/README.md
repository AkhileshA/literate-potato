# Module 08 — Elasticsearch

## Run it

```bash
docker compose up -d                       # start Elasticsearch on :9200
cargo run -p module-08-elasticsearch -- --seed  # index 5 products
cargo run -p module-08-elasticsearch            # query them
```

## What you learn

Same pattern as module 07 (custom `TableProvider` + `ExecutionPlan`), but for a
**document store** accessed over REST. The exec issues a `POST /{index}/_search`
and packs the returned documents into a `RecordBatch`.

### The pattern (identical to Kafka)

```
ElasticTable (TableProvider)
  └── scan(projection, filters, limit) -> ElasticExec (ExecutionPlan)
        └── execute() -> async fetch -> one RecordBatch
```

### What differs from module 07

- Elasticsearch is a **query once** source, not a stream. The exec returns a
  single batch via `RecordBatchStreamAdapter` + `futures::stream::once`.
- The `_source` of each hit is JSON; we deserialize into a `Product` struct.

### Where this falls short (and module 10 fixes it)

This implementation always fetches up to `size` documents and evaluates filters
locally. A production-grade provider would push predicates into the ES query
DSL (`match`/`range`/`term`), pass the `limit` to `size`, and paginate with
scroll/search_after. Module 10 shows how to wire pushdown correctly.

## Exercises

1. Add `size` (from `limit`) to the ES query body and confirm fewer docs come back.
2. Implement `supports_filters_pushdown` to translate a simple `col = value`
   filter into an ES `term` query.
3. Add a `range` filter on `price` pushed down to ES.

## Next

Module 09 queries Oracle via Arrow Flight SQL.
