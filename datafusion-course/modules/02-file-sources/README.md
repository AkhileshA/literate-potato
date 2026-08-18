# Module 02 — File sources

## Run it

```bash
cargo run -p module-02-file-sources
```

## What you learn

DataFusion treats any set of files as a **listing table**. When you register a
path, it:

1. Lists the files (or the directory) into **partitions**.
2. Infers a schema (or uses the one you give it).
3. On execution, decodes files in parallel and pushes **predicates** down to
   the file reader (e.g. Parquet statistics allow skipping whole row groups).

### Formats

| Format | Read | Write | Notes |
|--------|------|-------|-------|
| CSV    | `register_csv` / `read_csv` | `write_csv` | `CsvReadOptions::new()` — header, delimiter, inference |
| JSON   | `register_json` / `read_json` | `write_json` | JSON lines or JSON arrays |
| Parquet| `register_parquet` / `read_parquet` | `write_parquet` | Columnar + compressed, best default |
| Avro   | `register_avro` / `read_avro` | *(none)* | needs the `avro` feature flag |

### Schema inference vs. explicit schema

By default DataFusion infers types from the first N rows. For production you
almost always want to pin the schema:

```rust
use datafusion::arrow::datatypes::{DataType, Field, Schema};

let schema = Arc::new(Schema::new(vec![
    Field::new("id", DataType::Int64, false),
    Field::new("name", DataType::Utf8, false),
]));

let opts = CsvReadOptions::new().schema(&schema);
ctx.register_csv("t", "data.csv", opts).await?;
```

### Why Parquet wins for analytics

Parquet stores data **column-by-column**, with per-column statistics (min/max,
null counts) and compression. For `WHERE age > 30`, the reader can skip entire
row groups whose max age is ≤ 30 — never decoding the data. CSV/JSON always
decode the whole file.

## Exercises

1. Add `.schema(&schema)` to one of the CSV registrations and re-run — confirm
   the output is identical.
2. Write the `people` Avro data to Parquet and read it back (Avro → Parquet is
   a common migration path).
3. Partition your own output: `.write_parquet(path, opts, None)` on a
   partitioned DataFrame and list the resulting directory tree.

## Next

Module 03 gets into the DataFrame API and expression system in depth.
