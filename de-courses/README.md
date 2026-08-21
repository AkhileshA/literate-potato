# Data Engineering Course Library

This is a single, structured beginner-to-senior learning library. It contains course material, worked code, labs, failure drills, and projects—not a directory of external references.

## Study order

| Step | Study material | What you will be able to do |
|---:|---|---|
| 0 | [Foundations](00-foundations/COURSE.md) | Use Linux/Git/SQL, understand JVM/network/data-format basics |
| 1 | [Scala course](01-scala/COURSE.md) + [Scala labs](01-scala/LABS.md) | Write tested, typed, resource-safe data code |
| 2 | [Spark course](02-spark/COURSE.md) + [Batch labs](02-spark/BATCH-LABS.md) | Build, read, test, and tune batch pipelines |
| 3 | [Streaming labs](02-spark/STREAMING-LABS.md) | Operate replay-safe Kafka/Spark streams with bounded state |
| 4 | [Data sources course](03-data-sources/COURSE.md) + [Relational labs](03-data-sources/RELATIONAL-LABS.md) + [Event/storage labs](03-data-sources/EVENT-AND-STORAGE-LABS.md) | Select and integrate PostgreSQL, Oracle, Kafka, HDFS, ADLS/Blob, lakehouses, warehouses, and NoSQL stores |
| 5 | [Production engineering](04-production/COURSE.md) | Own quality, orchestration, SLOs, security, deployment, and incidents |
| 6 | [Capstones](05-capstones/PROJECTS.md) | Demonstrate senior-level design and operational judgment |

## What lives where

```text
00-foundations/       Prerequisite concepts and exercises
01-scala/             One course + one deep practical lab workbook
02-spark/             One course + batch and streaming lab workbooks
03-data-sources/      One course + relational and event/storage lab workbooks
04-production/        Reliability, quality, observability, security, delivery
05-capstones/         Integrated projects, ADR, and runbook templates
examples/             Runnable Scala/Spark starter project
resources/            Learning path, environment setup, SQL practice, trackers
```

## How to complete a lesson

1. Read the concept and type the example yourself.
2. Do the exercise before looking at any existing implementation.
3. Capture the stated evidence: test output, query plan, Spark UI metric, command result, or reconciliation query.
4. Write down what failed, why it failed, and the smallest reliable fix.
5. Do not proceed from a module until its checks pass.

## Practical setup

Follow [lab environment setup](resources/LAB-ENVIRONMENT.md). The runnable starter project is in [examples/scala-spark-starter](examples/scala-spark-starter/README.md). SQL schema and practice problems live in [resources/sql](resources/sql/EXERCISES.md).

## Progress and senior readiness

Use the [exercise tracker](resources/exercise-tracker/EXERCISE-TRACKER.md), [competency matrix](resources/COMPETENCY-MATRIX.md), and [90-day work ramp](resources/90-DAY-RAMP.md). Capstones are mandatory: senior performance includes diagnosis, trade-offs, recovery, and communication—not only writing transformations.

