# L1 — Custom `TableProvider` + `ExecutionPlan`

**Example:** `cargo run --bin df_ext_table`

This is the heart of extending DataFusion: make **any datastore** queryable
with SQL. You implement two traits:

1. `TableProvider` — the *table* the planner sees (schema, how to scan).
2. `ExecutionPlan` — the *physical operator* that actually emits
   `RecordBatch`es.

The example models a toy key/value store (`HashMap<ticker, price>`) and
queries it with ordinary SQL — with projection and ordering handled by
DataFusion.

---

## 1. `TableProvider`: what the planner knows

```rust
#[async_trait]
impl TableProvider for CustomStore {
    fn schema(&self) -> SchemaRef {
        Self::schema()                       // ticker: Utf8, price: Float64
    }

    fn table_type(&self) -> TableType {
        TableType::Base
    }

    async fn scan(
        &self,
        _state: &dyn Session,
        projection: Option<&Vec<usize>>,    // ← pushdown info
        _filters: &[Expr],                  // ← pushdown info
        _limit: Option<usize>,              // ← pushdown info
    ) -> Result<Arc<dyn ExecutionPlan>> {
        Ok(Arc::new(StoreExec::new(
            projection,
            self.schema(),
            Arc::new(StoreReader { data: Arc::clone(&self.data) }),
        )))
    }
}
```

The three `scan` arguments are **where pushdown happens**:

| Argument | Meaning | If you ignore it |
|----------|---------|------------------|
| `projection: Option<&Vec<usize>>` | column indices the query needs | you read everything, DataFusion discards the rest |
| `filters: &[Expr]` | predicates that *could* be applied in your source | they run as a normal `Filter` operator above you |
| `limit: Option<usize>` | a row cap you could honor early | DataFusion applies `Limit` later |

A production `TableProvider` implements `supports_filters_pushdown` and
translates `Expr`s into its own query language (SQL, an API call, a file
skip). Correctness is the same either way — pushdown is purely performance.

## 2. `ExecutionPlan`: the physical operator

```rust
#[derive(Debug)]
struct StoreExec {
    reader: Arc<StoreReader>,
    projection: Option<Vec<usize>>,
    projected_schema: SchemaRef,
    cache: Arc<PlanProperties>,
}
```

### `PlanProperties` — describing your operator

```rust
let projected_schema = project_schema(&schema, projection).unwrap();
let cache = Arc::new(PlanProperties::new(
    EquivalenceProperties::new(projected_schema.clone()),  // sort/order facts
    Partitioning::UnknownPartitioning(1),                  // 1 partition here
    EmissionType::Incremental,                             // batches over time
    Boundedness::Bounded,                                  // finite result
));
```

The scheduler uses these to decide distribution, buffering, and whether it
can pipeline your operator. Simple sources: `UnknownPartitioning(1)` +
`Bounded`.

### `execute()` — produce the stream

```rust
fn execute(
    &self,
    _partition: usize,
    _context: Arc<TaskContext>,
) -> Result<SendableRecordBatchStream> {
    // 1. Snapshot the store into Arrow columns (builders from unit 01!).
    let snapshot: Vec<(String, f64)> = /* lock + collect the HashMap */;

    let mut tickers = StringBuilder::new();
    let mut prices = Float64Builder::new();
    for (t, p) in &snapshot { tickers.append_value(t); prices.append_value(*p); }

    let full = RecordBatch::try_new(Self::schema(), vec![...])?;

    // 2. Honor the projection: drop unneeded columns *before* returning.
    let batch = match &self.projection {
        Some(ix) => full.project(ix)?,
        None => full,
    };

    // 3. Wrap in a stream. MemoryStream is the easy path for finite data.
    Ok(Box::pin(MemoryStream::try_new(vec![batch], self.projected_schema.clone(), None)?))
}
```

The other required methods — `name()`, `children()` (empty for a source),
`with_new_children()` — plus `DisplayAs` for a friendly name in plans.

## 3. The payoff

```rust
ctx.register_table("stocks", Arc::new(store))?;

let df = ctx
    .sql("SELECT ticker, price FROM stocks WHERE price > 150 ORDER BY price DESC")
    .await?;

println!("logical plan:\n{}\n", df.logical_plan().display_indent());
```

The logical plan shows `TableScan: stocks` where a real table would be —
plus a `Filter`, `Sort`, and `Projection` on top. Your custom source
participates in the full query pipeline: predicate/order/limit handled by
standard operators, column pruning honored via the projection you got.

---

## Exercises

1. Add a `volume` (Int64) column to the store and schema; update
   `StoreExec` to emit it, then query `SELECT ticker, volume`.
2. Implement `supports_filters_pushdown() -> bool` returning `true` and in
   `scan` print the `_filters` you receive — then run
   `WHERE price > 150` and note the expression.
3. (Stretch) Honor the projection by reading the store directly into only
   the projected columns instead of building the full batch first.

### Solutions

1. Add a `HashMap<String, (f64, i64)>` (or a second map), a third
   `Int64Builder`, and a third `Field`; everything else flows through.
2. `fn supports_filters_pushdown(&self) -> bool { true }` — the `scan` call
   then receives `[price > 150]`; you can pattern-match
   `Expr::BinaryExpr` to turn it into a hash-filter on read.
3. In `execute`, build only the projected columns:
   `projection.contains(&1)` guards the `prices` builder.

## Checkpoint

- [ ] I can implement `TableProvider` with `schema`, `table_type`, `scan`
- [ ] I can implement an `ExecutionPlan` with `PlanProperties` + `execute`
- [ ] I can explain what projection/filter/limit pushdown means
- [ ] I can emit a `SendableRecordBatchStream` via `MemoryStream`
