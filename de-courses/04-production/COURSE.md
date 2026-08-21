# Course 7 — Production Data Engineering and Senior Practice

**Duration:** 5 weeks · **Outcome:** own data products across design, delivery, reliability, security, incidents, and stakeholder communication.

## Data modeling and contracts

Study grain, business keys, facts/dimensions, star schemas, normalization, SCD types, snapshots, event modeling, data vault concepts at awareness level, semantic metrics, schema contracts, nullability, units, time zones, and reference data. Define the grain in one sentence before writing a table.

**Lab:** Model orders/payments/refunds for operational and analytical uses. Reconcile daily revenue across event, OLTP, and curated tables; specify which timestamp drives each metric.

## Orchestration and dependency design

Learn DAGs, task boundaries, data-aware dependencies, schedules, event triggers, retries, timeouts, pools/concurrency, SLAs, backfills, catch-up, parameterization, environments, and sensors. A scheduler does not make a non-idempotent task safe.

**Lab:** Build a three-stage DAG with immutable inputs, staging output, validation, atomic publish, replay, and a bounded backfill. Inject a partial failure after write but before success acknowledgment.

## Data quality and testing pyramid

- unit tests for transformation rules;
- contract/schema tests at boundaries;
- integration tests for formats, database, and publication;
- quality checks for freshness, completeness, uniqueness, validity, referential integrity, distribution, and reconciliation;
- end-to-end smoke tests in deployment;
- periodic disaster-recovery and restore tests.

Define severity and ownership. An alert with no action is noise. Avoid checks that only say “row count > 0.”

## Observability and SLOs

Instrument structured logs, metrics, traces/lineage where available, job/task states, row/byte counts, reject counts, lag, event-time freshness, duration, throughput, skew, shuffle/spill, resource use, and sink health.

Example SLI definitions:

- **freshness:** current time minus maximum successfully published event time;
- **completeness:** reconciled expected keys/records divided by expected;
- **correctness:** records passing defined invariants divided by evaluated records;
- **availability:** successful consumer queries or on-time dataset publications.

Set SLOs with consumers and error budgets. Separate symptoms users feel from internal causes.

## Reliability patterns

Practice idempotency, deterministic output, immutable raw data, checkpoints/watermarks, transactions, staging + atomic publish, merge keys, deduplication, outbox/inbox patterns, circuit breakers, bounded retry with jitter, backpressure, bulkheads, rate limits, and load shedding. Document replay boundaries and irreversible side effects.

## Security, privacy, and governance

Learn classification, least privilege, managed identity/service principals, secrets managers, encryption in transit/at rest, network segmentation, audit logs, column/row controls, masking/tokenization, retention/legal hold, lineage, catalog ownership, and deletion obligations. Treat logs, checkpoints, dead-letter topics, backups, and test extracts as data copies subject to policy.

**Threat-model lab:** For a customer pipeline, identify assets, actors, trust boundaries, abuse/failure cases, controls, residual risk, and verification.

## CI/CD and platform practices

Build reproducibly; pin compatible dependencies; scan and test; promote artifacts rather than rebuilding per environment; separate code/config/secrets; validate infrastructure; use canary/shadow/dual-run when justified; make schema migration ordering explicit; and define rollback/roll-forward plus data repair.

## Incident response

1. Declare severity and incident owner.
2. Stabilize/contain without destroying evidence.
3. Establish impact and timeline from telemetry.
4. Communicate facts, unknowns, next update, and workstreams.
5. Recover and validate data, not just green job status.
6. Write a blameless postmortem with systemic actions, owners, and due dates.

**Drills:** stale executive dashboard, duplicate payments downstream, Spark job regression, Kafka lag, source schema break, expired credential, storage throttling, bad backfill, accidental sensitive-field exposure.

## Senior design review checklist

- What user/business outcome and SLO are we serving?
- What is the source of truth, grain, ownership, and contract?
- What scale assumptions are measured versus guessed?
- Where are consistency and transaction boundaries?
- What happens on retry, duplicate, late arrival, reordering, partial write, and replay?
- How are backfills isolated from live traffic?
- What is the security/privacy classification and deletion path?
- How will we observe, test, deploy, roll back, repair, and operate it?
- What are cost drivers and capacity limits?
- What simpler alternative was rejected, and why?

## Leadership practice

Write concise decision records, identify unknowns, run small experiments, give evidence-based reviews, mentor through questions and examples, negotiate scope/SLO trade-offs, and reduce toil. Senior engineers make the team’s future work safer and easier, not just their own code faster.

