# 90-Day Team Ramp-Up Plan

This runs alongside the longer curriculum. It accelerates useful contribution but does not compress years of judgment into 90 days.

## Days 1–30: map and operate safely

- Obtain approved access; understand data classification, secrets, environments, deploy/review process, and on-call expectations.
- Draw one end-to-end production lineage: source → ingestion → Kafka/files → Spark → store → consumer.
- Shadow one deployment, backfill, data-quality issue, and incident review.
- Read five recent incidents and list recurring failure classes.
- Run one representative job in development; locate its code, config, logs, Spark UI, scheduler record, inputs, output, owner, SLO, and runbook.
- Deliver two low-risk improvements: a missing test/metric/runbook clarification and one small bug or toil fix.

**Checkpoint:** explain one pipeline to a senior engineer, including grain, replay boundary, bottleneck, failure modes, and consumer impact.

## Days 31–60: own a bounded pipeline

- Take primary ownership of a low/medium-risk pipeline with a named mentor/reviewer.
- Establish a baseline for volume, freshness, duration, cost, rejects, Kafka lag or database source impact.
- Fix one evidence-backed performance/reliability issue.
- Exercise a backfill/replay in a non-production environment and update the runbook.
- Participate in design/code reviews; ask about contracts, idempotency, observability, and rollback.
- Present one internal learning session on a measured issue, not a generic technology overview.

**Checkpoint:** deploy a reversible change, monitor it, validate data, and communicate the result.

## Days 61–90: improve the system around the pipeline

- Own one production change end to end.
- Lead a small design review with alternatives and an ADR.
- Add or tighten an SLO/alert and prove the alert has an action.
- Run a failure drill or game day and close at least one systemic follow-up.
- Identify a repeated team pain point and propose a platform/library/process improvement with adoption and rollback plan.
- Create a next-quarter skills plan from the competency matrix and manager feedback.

**Checkpoint:** demonstrate independent diagnosis and safe recovery while knowing when to escalate.

## Questions to ask your team

- Which datasets cause the largest customer or financial impact when wrong?
- What are the top three recurring incidents and largest cost drivers?
- Where are the true system-of-record and transaction boundaries?
- Which pipeline is hardest to replay, backfill, or reconcile?
- What Spark/Kafka/database defaults has this platform intentionally changed?
- Which schemas or metrics are politically/business sensitive?
- What action should on-call never take without a second reviewer?

