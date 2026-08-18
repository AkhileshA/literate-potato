# Module 11 — Query optimization

## Run it

```bash
cargo run -p module-11-query-optimization
```

## What you learn

DataFusion has a **logical optimizer** that rewrites the query plan before
execution. Rules like `predicate pushdown`, `projection pushdown`, `eliminate
limit`, `simplify expressions` run automatically. You can add your own.

### The OptimizerRule trait

```rust
pub trait OptimizerRule {
    fn name(&self) -> &str;
    fn rewrite(&self, plan: LogicalPlan, config: &dyn OptimizerConfig)
        -> Result<Transformed<LogicalPlan>>;
    fn apply_order(&self) -> Option<ApplyOrder>; // TopDown / BottomUp / None
}
```

`rewrite` receives a plan node and returns:
- `Transformed::no(plan)` — unchanged (the optimizer iterates to a fixed point).
- `Transformed::yes(new_plan)` — rewritten.

`apply_order` controls traversal: `TopDown`/`BottomUp` let the optimizer recurse
through the tree for you; `None` means you recurse manually.

### The demo

Our `LimitCapRule` caps any `LIMIT n` at 1000. The `EXPLAIN` output shows the
capped plan — proof the rule ran.

### Registering rules

In datafusion 54.1.0 you register rules via `SessionStateBuilder`:

```rust
let state = SessionStateBuilder::new_with_default_features()
    .with_optimizer_rule(Arc::new(LimitCapRule { cap: 1000 }))
    .build();
let ctx = SessionContext::new_with_state(state);
```

### When to write a rule

- **Guardrails** — cap resources, forbid full-table scans, require partition
  filters.
- **Domain rewrites** — turn a specific function into a cheaper equivalent.
- **Source-specific pushdown** — teach the optimizer that a custom source can
  absorb a predicate.

## Exercises

1. Add a rule that rewrites `x = 1 AND x = 1` to `x = 1` (dedup).
2. Write a rule that renames a `TableScan` node from `counter` to `counter_v2`
   (a "view redirect" rule).
3. Make the rule a no-op for plans already capped, and confirm the optimizer
   reaches a fixed point.

## Next

Module 12: production tuning (parallelism, memory, batching, observability).
