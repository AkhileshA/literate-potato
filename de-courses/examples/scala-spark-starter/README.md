# Scala/Spark Starter

This small project supports the Spark course; it is not a production template.

## Run

1. Confirm JDK/Scala/Spark compatibility for your environment.
2. From this directory, run `sbt test`.
3. Package with `sbt package` and submit using the Spark tooling/configuration approved for your lab.

The example deliberately keeps transformation logic separate from `main` so it can be tested locally. Extend it with explicit input schema validation, quarantine output, metrics, staging/atomic publication, integration tests, and configuration parsing.

## Exercises

- Add records with equal event/ingestion timestamps and define a final deterministic tie-breaker.
- Handle status changes and refunds without double counting.
- Add null, invalid decimal, empty-input, time-zone, and overflow tests.
- Read the formatted physical plan and identify exchange/sort nodes.
- Generate skew and compare join strategies and task metrics.
- Replace direct overwrite with a replay-safe publication design.

