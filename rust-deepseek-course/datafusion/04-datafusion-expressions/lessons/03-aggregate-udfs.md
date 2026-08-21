# L3 — Aggregate UDFs (`Accumulator`)

**Example:** `cargo run --bin df_aggr`

Aggregates reduce *many rows to one per group* (`SUM`, `AVG`, `COUNT`).
Custom aggregates in DataFusion are written as an **`Accumulator`**: a
mutable state object DataFusion feeds batches into, merges between partitions,
and finally asks for the result.

---

## 1. The lifecycle

```
new Accumulator (per group / per partial)
        │  update_batch(values)        ← feed rows
        ▼
    state  ──serialized──► merge_batch(states)   ← combine partials
        │
        ▼
    evaluate()  →  ScalarValue          ← final answer
```

- `update_batch(&[ArrayRef])` — absorb a batch of rows (called repeatedly).
- `state() -> Vec<ScalarValue>` — your intermediate state, for partial
  aggregation handoff.
- `merge_batch(&[ArrayRef])` — merge another accumulator's state into yours.
- `evaluate() -> ScalarValue` — produce the final value.

In v54 `state()` and `evaluate()` use `ScalarValue`; the factory receives
`AccumulatorArgs` (input/return types, sort hints) which simple UDAFs ignore.

## 2. Writing `TrimmedMeanAccumulator`

The example implements `mean_trimmed`: drop the min and max, average the rest.

```rust
#[derive(Debug, Default)]
struct TrimmedMeanAccumulator {
    values: Vec<f64>,            // our entire intermediate state
}
```

**Update** — absorb rows:

```rust
fn update_batch(&mut self, values: &[ArrayRef]) -> DfResult<()> {
    let arr = values[0].as_any().downcast_ref::<Float64Array>().unwrap();
    self.values.extend(arr.iter().flatten());   // flatten() skips nulls
    Ok(())
}
```

**State** — describe the partial result. This example serializes the buffer
into a comma-joined string (a simplification; real UDAFs use typed lists):

```rust
fn state(&mut self) -> DfResult<Vec<ScalarValue>> {
    let joined = self.values.iter().map(|v| v.to_string())
        .collect::<Vec<_>>().join(",");
    Ok(vec![ScalarValue::Utf8(Some(joined))])
}
```

**Merge** — accept another partial state:

```rust
fn merge_batch(&mut self, states: &[ArrayRef]) -> DfResult<()> {
    let arr = states[0].as_any().downcast_ref::<StringArray>().unwrap();
    for v in arr.iter().flatten() {
        for part in v.split(',') {
            if let Ok(x) = part.parse::<f64>() {
                self.values.push(x);
            }
        }
    }
    Ok(())
}
```

**Evaluate** — compute the final answer:

```rust
fn evaluate(&mut self) -> DfResult<ScalarValue> {
    let result = if self.values.len() <= 2 {
        self.values.iter().sum::<f64>() / self.values.len().max(1) as f64
    } else {
        let mut sorted = self.values.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let inner = &sorted[1..sorted.len() - 1];   // drop min & max
        inner.iter().sum::<f64>() / inner.len() as f64
    };
    Ok(ScalarValue::Float64(Some(result)))
}
```

Plus `size()` — how many bytes the state holds (the planner uses it to
choose partial-aggregation strategies).

## 3. Registering with `create_udaf`

```rust
let mean_trimmed = create_udaf(
    "mean_trimmed",
    vec![DataType::Float64],               // input types
    Arc::new(DataType::Float64),           // return type
    Volatility::Immutable,
    Arc::new(|_args| Ok(Box::new(TrimmedMeanAccumulator::default()))),  // factory
    Arc::new(vec![DataType::Utf8]),        // state type(s)
);
ctx.register_udaf(mean_trimmed);
```

The **factory** closure returns a *fresh* accumulator per group — DataFusion
calls it whenever a new group begins. Use `default()` for stateless
configurations; pull real config (e.g. a trim fraction) from `AccumulatorArgs`
when you need it.

Then use it like any aggregate:

```rust
let df = ctx
    .sql("SELECT student, mean_trimmed(score) AS avg_no_outliers
          FROM grades GROUP BY student")
    .await?;
```

For `amy` (90, 85, 70, 95, 60) the trimmed mean drops 95 and 60 → (90+85+70)/3
= 81.7, compared to `AVG` = 80 — outlier-resistant.

## 4. Why the state machinery exists

DataFusion runs aggregates in parallel: each partition accumulates locally,
then partial states are **merged**. Your `state`/`merge_batch` pair is what
makes that correct — even across threads and nodes. The more compact your
state, the faster the merge phase.

---

## Exercises

1. Implement `median` — sort the buffered values and return the middle
   element (or midpoint average for even counts).
2. Implement `spread = max - min` using the same lifecycle; decide what
   `state()` should serialize.
3. (Stretch) Give your accumulator a real typed state: return
   `Vec<ScalarValue>` of all values (one per value) instead of a joined
   string, and adjust `merge_batch` to read `Float64Array`s.

### Solutions

1. Reuse the `evaluate` skeleton:
   ```rust
   let mut s = self.values.clone();
   s.sort_by(|a, b| a.partial_cmp(b).unwrap());
   let mid = s.len() / 2;
   Ok(ScalarValue::Float64(Some(if s.len() % 2 == 0 {
       (s[mid - 1] + s[mid]) / 2.0
   } else {
       s[mid]
   })))
   ```
2. Track `min`/`max` incrementally in `update_batch` and return
   `ScalarValue::Float64(Some(max - min))`; state is two scalars
   (`[min, max]`), merged by `min().min()` / `max().max()`.
3. `state()` → `self.values.iter().map(|v| ScalarValue::Float64(Some(*v))).collect()`;
   `merge_batch` downcasts to `Float64Array` and extends — cleaner and
   lossless.

## Checkpoint

- [ ] I can implement all four `Accumulator` methods for a custom aggregate
- [ ] I can register a UDAF with `create_udaf` and a factory closure
- [ ] I can explain when `update_batch` vs `merge_batch` runs
- [ ] I can design a compact `state()` for a given aggregate
