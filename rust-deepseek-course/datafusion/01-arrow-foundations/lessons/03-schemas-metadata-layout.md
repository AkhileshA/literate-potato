# L3 — Schemas, metadata & memory layout

**Example:** `cargo run --bin arrow_schema`

A `Schema` is more than a list of names — it's the **contract** for your
data: types, nullability, and metadata that travels with the data through
files, IPC, and across processes. Understanding the physical layout behind
the contract explains *why* columnar processing is fast.

---

## 1. Field metadata

Fields can carry arbitrary `String -> String` metadata (units, provenance,
tags, encoding hints):

```rust
use arrow::datatypes::{DataType, Field, Schema};
use std::collections::HashMap;

let mut meta = HashMap::new();
meta.insert("unit".to_string(), "C".to_string());

let field = Field::new("temp", DataType::Float64, false).with_metadata(meta);
```

Later you (or a writer tool) can read it back with
`schema.field_with_name("temp").metadata()`.

## 2. Schema-level metadata

The schema itself also has a metadata map — the place for table-level facts
(source system, format version, …):

```rust
let schema = Schema::new_with_metadata(
    vec![
        field,
        Field::new("city", DataType::Utf8, true),   // nullable
        Field::new("day", DataType::Date32, false),
    ],
    HashMap::from([("source".into(), "sensor".into())]),
);
```

Query helpers keep metadata lookups ergonomic:

```rust
schema.metadata();                                     // {source: sensor}
schema.index_of("city").is_ok();                       // true
schema.index_of("temp").is_ok();                       // true
schema.index_of("nonexistent").is_ok();                // false
```

## 3. The physical layout: buffers, not objects

Behind the API, every array is a small set of **contiguous byte buffers**.
For a primitive array (say `Int32Array`):

```
   Int32Array  [ 1, 2, null, 4 ]

   validity bitmap (1 bit per slot)     data buffer (4 bytes * len)
   ┌─┬─┬─┬─┐                            ┌────┬────┬────┬────┐
   │1│1│0│1│                            │ 1  │ 2  │ 0  │ 4  │  (null slot = 0)
   └─┴─┴─┴─┘                            └────┴────┴────┴────┘
```

- **Data buffer** — one value after another. `value(i)` is `data[i]`, an
  offset multiply away from the start. No per-value pointers, no heap
  allocations.
- **Validity bitmap** — 1 bit per slot. `is_null(i)` is one bit test.
- Together: **SIMD-friendly**. The CPU can stream the data buffer with no
  branching, and nulls can be handled as a mask afterwards.

This is why Arrow/DataFusion beat row-oriented engines on analytics: *most
operations never touch the rows you don't need* (projection) and columns can
be processed as flat arrays (vectorization).

Strings add one indirection: an **offsets buffer** (`i32`/`i64` starts into a
contiguous byte buffer), so a `StringArray` is offsets + one big byte buffer
— still two flat buffers, still cache friendly.

---

## Exercises

1. Build a schema with 3 fields where 2 are nullable; print
   `field(i).is_nullable()` for each.
2. Attach metadata to a field and read it back via `field_with_name`.
3. (Stretch) For a `StringArray` of 5 values, how many buffers does Arrow use
   (see `arr.buffers().len()`)? Explain what each one holds.

### Solutions

1.
   ```rust
   for f in schema.fields() {
       println!("{} nullable={}", f.name(), f.is_nullable());
   }
   ```
2.
   ```rust
   let f = schema.field_with_name("temp").unwrap();
   assert_eq!(f.metadata().get("unit").unwrap(), "C");
   ```
3. Three buffers: validity bitmap, offsets, and the concatenated bytes.

## Checkpoint

- [ ] I can attach and read field and schema metadata
- [ ] I can describe the validity-bitmap + data-buffer layout
- [ ] I can explain why flat buffers make SIMD and vectorization possible
- [ ] I know where the offsets buffer lives in a `StringArray`
