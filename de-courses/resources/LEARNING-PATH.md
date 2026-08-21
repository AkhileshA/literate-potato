# Learning Path: Beginner to Senior Data Engineer

## Diagnostic first

Time-box this to four hours. You may test out of a module only if you can explain your choices and pass its practical assessment.

1. Write SQL for deduplication, sessionization, a rolling 7-day metric, and a slowly changing dimension.
2. In Scala, parse invalid input without throwing, transform a collection, and test the behavior.
3. Explain what happens from `spark.read` to task completion, including stages, shuffles, partitions, executors, and retries.
4. Explain Kafka offsets, consumer groups, partition ordering, replication, and delivery semantics.
5. Compare HDFS, Azure Blob/ADLS, PostgreSQL, Oracle, Redis, Cassandra, Elasticsearch, and a warehouse for three workloads.
6. Diagnose a hypothetical slow join using evidence from a physical plan and runtime metrics.
7. Design a replay-safe pipeline and a backfill procedure.

Score each 0–3: 0 unknown, 1 vocabulary only, 2 can implement with help, 3 can teach and troubleshoot. A phase may be skipped only with all items at 3 and its assessment passed.

## 40-week core schedule

| Weeks | Focus | Exit evidence |
|---|---|---|
| 1–4 | Foundations: Linux, Git, SQL, networking, JVM, formats | Foundation project and SQL assessment |
| 5–8 | Scala | Tested ingestion library and code review |
| 9–11 | Distributed systems, Hadoop, HDFS | Failure-mode memo and HDFS lab |
| 12–17 | Spark core, SQL, tuning | Batch pipeline with before/after benchmarks |
| 18–21 | Kafka | Producer/consumer system and lag drill |
| 22–24 | Structured Streaming | Stateful replay-safe stream with recovery test |
| 25–28 | PostgreSQL and Oracle | Schema, explain plans, indexing experiment, CDC design |
| 29–31 | Other data stores and selection | Architecture decision records for 5 workloads |
| 32–34 | Azure storage, formats, lakehouse | Partitioned lakehouse project and cost model |
| 35–37 | Modeling, orchestration, quality, observability | Operated DAG with SLOs and alerts |
| 38–40 | Security, CI/CD, capstone design | Production-readiness review |

Then spend 8–12 weeks on capstones and incident simulations. If your real team uses a managed platform (Databricks, HDInsight, Synapse, Fabric, EMR, Cloudera, Kubernetes), add its operational course after the open-source fundamentals.

## Weekly cadence

- 30% concepts: read, draw systems from memory, answer “why?”
- 45% hands-on: implement, break, recover, benchmark
- 15% production reading: query plans, Spark UI, metrics, incident reports
- 10% communication: design document, code review, demo, or postmortem

Use retrieval practice: begin each week by recreating the prior week’s key diagram and commands without notes.

## Gates

### Gate 1 — competent implementer (week 8)

Can write idiomatic, tested Scala; use Git safely; reason in SQL; inspect files and processes; explain serialization and memory at a practical level.

### Gate 2 — distributed data engineer (week 17)

Can predict Spark execution, eliminate common bottlenecks, choose partitions, interpret plans/UI metrics, and explain HDFS behavior during failure.

### Gate 3 — batch and streaming owner (week 24)

Can design offset/checkpoint strategy, handle late data, control state, recover from failure, and state the actual—not advertised—delivery guarantee of the whole pipeline.

### Gate 4 — storage and architecture practitioner (week 34)

Can select stores by access pattern, consistency, scale, operational burden, governance, and cost. Can tune relational access and design lake layouts without small-file or partition-cardinality pathologies.

### Gate 5 — senior-ready (week 40+)

Can lead design reviews, quantify trade-offs, set SLOs, make deployments reversible, run incidents, mentor through feedback, and reduce systemic rather than local risk.

## What to learn at work in parallel

- Your team’s source-to-consumer data lineage and top five business-critical pipelines.
- Deployment, secrets, identity, network boundaries, catalogs, and access request process.
- Scheduler conventions, environments, on-call rotation, dashboards, escalation policy, and recent incidents.
- Cost drivers: compute, storage transactions, network egress, retention, replication, and license constraints.
- Local coding standards, schema contracts, review expectations, and definition of done.

Never practice destructive operations against shared environments. Use isolated accounts, schemas, topics, containers, and clusters.

