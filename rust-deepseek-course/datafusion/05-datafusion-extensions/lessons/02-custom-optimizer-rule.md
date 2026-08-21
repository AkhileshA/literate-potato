# L2 — Custom `OptimizerRule`

**Example:** `cargo run --bin df_ext_rule`

The optimizer rewrites `LogicalPlan`s into *equivalent but faster* forms —
filter pushdown, projection pruning, constant folding, join reordering.
Writing your own rule is the other big extension point: teach DataFusion
tricks specific to your data or functions.

---

## 1. Anatomy of a rule

```rust
use datafusion::optimizer::{OptimizerConfig, OptimizerRule};
use datafusion::common::tree_node::{Transformed, TreeNode};

#[derive(Debug, Default)]
struct EqToUdfRule {}

impl OptimizerRule for EqToUdfRule {
    fn name(&self) -> &str { "eq_to_udf_rule" }

    fn supports_rewrite(&self) -> bool { true }

    fn apply_order(&self) -> Option<ApplyOrder> {
        Some(ApplyOrder::BottomUp)
    }

    fn rewrite(
        &self,
        plan: LogicalPlan,
        _config: &dyn OptimizerConfig,
    ) -> Result<Transformed<LogicalPlan>> {
        plan.map_expressions(|expr| self.rewrite_expr(expr))
    }
}
```

Three decisions:

- **`supports_rewrite()` → true** — opt into the modern `rewrite` API (the
  whole-plan rewriting is orchestrated by the optimizer; your `rewrite` only
  touches one node at a time).
- **`apply_order()`** — `BottomUp` (children before parents, the usual
  choice) or `TopDown`.
- **`rewrite()`** — transform this one plan node, returning `Transformed`
  so the optimizer knows whether anything changed.

`map_expressions` runs your expression rewriter over every `Expr` attached to
the node; recursion through the plan tree is handled for you.

## 2. Rewriting expressions: `transform_up`

```rust
fn rewrite_expr(&self, expr: Expr) -> Result<Transformed<Expr>> {
    expr.transform_up(|expr| match expr {
        Expr::BinaryExpr(BinaryExpr { left, op: Operator::Eq, right }) => {
            // only rewrite when one side is a constant
            if is_const(&left) || is_const(&right) {
                Ok(Transformed::yes(Expr::ScalarFunction(
                    ScalarFunction::new_udf(
                        Arc::new(ScalarUDF::new_from_impl(AlwaysTrueUdf::new())),
                        vec![*left, *right],
                    ),
                )))
            } else {
                Ok(Transformed::no(Expr::BinaryExpr(BinaryExpr {
                    left, op: Operator::Eq, right,
                })))
            }
        }
        other => Ok(Transformed::no(other)),
    })
}

fn is_const(e: &Expr) -> bool {
    matches!(e, Expr::Literal(..))
}
```

- `transform_up` walks the `Expr` tree bottom-up, letting inner rewrites
  happen before outer ones.
- Return `Transformed::yes(new)` when you changed something, `Transformed::no(same)`
  otherwise — the optimizer tracks whether anything moved and can skip
  further passes.
- The pattern-match only fires on `=`; `<`, `>`, `<>` fall through to
  `Transformed::no`.

Here the rule rewrites `age = 22` into a call to `my_eq(person.age, 22)`.

## 3. The UDF the rule emits

Rules must produce *valid* expressions. The target here is a tiny
`ScalarUDFImpl` that always returns true:

```rust
impl ScalarUDFImpl for AlwaysTrueUdf {
    fn name(&self) -> &str { "my_eq" }
    fn signature(&self) -> &Signature { &self.signature }   // any(2, Immutable)
    fn return_type(&self, _arg_types: &[DataType]) -> Result<DataType> {
        Ok(DataType::Boolean)
    }
    fn invoke_with_args(&self, _args: ScalarFunctionArgs) -> Result<ColumnarValue> {
        Ok(ColumnarValue::Scalar(ScalarValue::Boolean(Some(true))))
    }
}
```

`new_from_impl` wraps it so the rule can drop it straight into an `Expr` —
no session registration needed for plan rewriting (though execution requires
it; `new_from_impl` handles that registration automatically).

## 4. Observing the effect

```rust
ctx.add_optimizer_rule(Arc::new(EqToUdfRule {}));

let plan = ctx.sql("SELECT * FROM person WHERE age = 22").await?.into_optimized_plan()?;
println!("optimized plan:\n{}\n", plan.display_indent());
```

The plan shows the filter replaced by `my_eq(person.age, Int32(22))`. Because
`my_eq` always returns true, `WHERE age = 22` suddenly matches *all* rows —
a deliberately silly rewrite that makes the rule's effect unmistakable. And
`WHERE age > 22` is untouched, proving the rule only fires on `=`.

---

## Exercises

1. Extend the rule to also rewrite `!=` (i.e. `Operator::NotEq`) into a
   `my_neq` UDF.
2. Change `is_const` to also accept `Expr::ScalarVariable` (e.g. `@x`), and
   explain whether the rewrite stays valid.
3. (Stretch) Write a rule that *removes* redundant filters: drop a
   `LogicalPlan::Filter` whose predicate is `lit(true)`.

### Solutions

1. Match `op: Operator::Eq | Operator::NotEq`, pick the UDF by operator,
   and keep the same `transform_up` skeleton.
2. Valid in the sense that the expression tree still type-checks (both sides
   become function args), but the UDF now receives a non-constant — your
   signature (`any(2)`) still covers it. Real rules must re-check types
   after rewriting.
3. In `rewrite`, match on `LogicalPlan::Filter` whose predicate is
   `Expr::Literal(ScalarValue::Boolean(Some(true)))`, and return
   `Transformed::yes(*input)` (the filter's child) to splice it out.

## Checkpoint

- [ ] I can implement `OptimizerRule` with the `rewrite` + `map_expressions` API
- [ ] I can use `Expr::transform_up` + `Transformed::yes/no` correctly
- [ ] I can register a rule via `ctx.add_optimizer_rule`
- [ ] I can verify rewrites in `into_optimized_plan()` output
