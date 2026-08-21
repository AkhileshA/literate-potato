# Production Runbook Template

## Service/dataset

- Owner and escalation:
- Purpose and consumers:
- Business impact/severity:
- SLOs and dashboards:
- Source of truth and grain:

## Architecture and dependencies

- Inputs, outputs, scheduler/query/topic/checkpoint identifiers:
- Identity/secrets/network dependencies (never paste credentials):
- Expected volume, duration, freshness, reject rate:

## Triage

1. Confirm consumer impact and incident scope.
2. Check freshness/completeness/correctness, not only job state.
3. Inspect recent deployment/config/schema/infrastructure changes.
4. Locate the bottleneck/failure using logs, metrics, plans, Spark UI, Kafka lag, and database health.
5. Preserve evidence and record timestamps.

## Safe recovery procedures

For each procedure state prerequisites, exact bounded scope, expected output, validation, side effects, rollback, and escalation point.

- restart/resume:
- replay from offset/checkpoint:
- backfill date/key range:
- quarantine/reprocess invalid records:
- restore/republish dataset:
- reduce load or disable consumer:

## Validation

- source/target reconciliation:
- duplicate/missing key checks:
- schema and quality checks:
- downstream confirmation:
- monitoring period after recovery:

## Known failure modes

| Symptom | Likely causes | Evidence | Safe action | Escalate when |
|---|---|---|---|---|
| | | | | |

## Change history and last drill date

