# Capstones and Senior-Readiness Assessments

Complete Capstone A and B; choose C or D. Use synthetic/non-sensitive data. Each project needs code, tests, architecture/design doc, ADRs, benchmark, dashboard specification, runbook, incident report, and a 20-minute defense.

## Capstone A — Batch lakehouse and database integration

**Scenario:** Oracle/PostgreSQL order and reference data must be incrementally ingested, reconciled, and served from Azure-backed analytical tables.

Required:

- consistent snapshot/incremental strategy including updates/deletes;
- bounded JDBC parallelism and source-impact measurement;
- immutable landing, validation/quarantine, curated model;
- Spark joins with intentional strategies and skew handling;
- Parquet/table-format layout with pruning and compaction evidence;
- SCD dimension and daily facts;
- idempotent backfill and atomic publication;
- RBAC/ACL/lifecycle/cost design;
- source-to-target reconciliation and data-loss recovery drill.

## Capstone B — Real-time event product

**Scenario:** Kafka events produce near-real-time operational metrics and durable curated history.

Required:

- event key/schema/compatibility and partition plan;
- Spark Structured Streaming event-time windows, late-data policy, bounded state;
- checkpointing and idempotent/transactional sink boundary;
- invalid event isolation and replay tooling;
- lag/freshness/correctness SLOs and alerts;
- hot partition, downstream outage, restart, and schema-break drills;
- proof of semantics using controlled duplicate and failure injection.

## Capstone C — Platform migration

Plan HDFS-to-ADLS migration for several petabytes while legacy jobs continue. Include inventory/lineage, compatibility, permissions, bandwidth/time/cost model, checksum reconciliation, dual-run/cutover, rollback, small-file remediation, retention, and operating-model change.

## Capstone D — Data platform design

Design a multi-tenant platform supporting batch, CDC, streaming, governed lakehouse data, PostgreSQL/Oracle sources, and BI/ML consumers. Cover tenancy, resource isolation, catalog, identity, network, deployment, SLOs, cost allocation, disaster recovery, developer experience, and phased adoption. Avoid a product shopping list; defend interfaces and boundaries.

## Evaluation rubric (100 points)

| Area | Points | Senior signal |
|---|---:|---|
| Correctness and contracts | 20 | Edge cases, reconciliation, semantics are explicit |
| Reliability and recovery | 20 | Failure injection, replay, repair, DR are demonstrated |
| Performance and cost | 15 | Representative benchmark and evidence-based tuning |
| Architecture judgment | 15 | Trade-offs, rejected options, and reversibility are clear |
| Operability | 15 | Actionable telemetry, SLOs, alerts, and runbooks |
| Security/governance | 10 | Least privilege, classification, lineage, retention/deletion |
| Communication | 5 | Clear defense and honest unknowns |

Pass: 80 overall, at least 70% in every area. “Works on my laptop” cannot pass reliability or operability.

## Senior interview/defense prompts

1. Why this store rather than PostgreSQL, Kafka, HDFS, or object storage?
2. Where can duplication/loss occur? Prove the answer.
3. What fails first at 10× volume and how will you detect it?
4. Show the physical plan and dominant cost.
5. How do you recover from partial publication?
6. How do backfills coexist with live workloads?
7. Which choice would you revisit with different SLOs?
8. What operational burden did the design create for another team?

