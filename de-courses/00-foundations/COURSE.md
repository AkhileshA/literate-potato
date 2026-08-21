# Course 0 — Engineering and Data Foundations

**Duration:** 4 weeks · **Prerequisite:** basic programming · **Outcome:** operate confidently at a terminal, reason in SQL, and understand the machine/network/data-format foundations beneath data platforms.

## Module 1: Linux, processes, and files

Learn paths, permissions, pipes, exit codes, environment variables, signals, processes/threads, CPU versus I/O wait, memory, disks, logs, SSH, and schedulers. Practice `rg`, `find`, `sort`, `uniq`, `cut`, `awk`, `sed`, `xargs`, `jq`, `ps`, `top`, `lsof`, `df`, `du`, and checksums.

**Exercises**

1. Profile a 2 GB generated CSV without loading all of it into memory. Report row count, invalid rows, cardinality, nulls, and top values.
2. Make a pipeline fail on malformed input; prove the exit code propagates and the partial result is not published.
3. Compare buffered sequential reads with many tiny-file reads. Explain the system-call and metadata overhead.
4. Send SIGTERM to a long-running program and implement a graceful shutdown checkpoint.

## Module 2: Git and delivery basics

Learn commits, branches, merge/rebase concepts, resolving conflicts, `.gitignore`, diffs, tags, code review, semantic changes, and CI gates. Know how to inspect history and revert safely; do not rewrite shared history casually.

**Exercises**

- Create a feature branch, add tests, deliberately create and resolve a conflict, then review the final diff.
- Revert a bad change using a new commit. Write a short pull-request description with risk and validation.

## Module 3: Networking and service basics

Learn DNS, IP/ports, TCP, TLS, HTTP, proxies, load balancing, timeouts, retries with jitter, connection pools, serialization, authentication versus authorization, and the danger of retry storms.

**Exercises**

- Use `curl -v` against a local service and label DNS/connect/TLS/response phases.
- Simulate a transient error. Implement bounded exponential backoff and an idempotency key; show why unbounded retry is unsafe.
- Estimate throughput with Little’s Law and validate it with a load test.

## Module 4: SQL from fundamentals to analytics

Learn relational algebra intuition; DDL/DML; NULL and three-valued logic; joins; grouping; subqueries/CTEs; window functions; set operations; constraints; normalization; transactions and isolation; query plans; and indexes.

**Required problems**

1. Latest valid record per business key with deterministic tie-breaking.
2. Seven-day rolling active users without double counting.
3. Gaps-and-islands sessions using a 30-minute inactivity boundary.
4. Funnel conversion with event ordering.
5. SCD Type 2 dimension with non-overlapping validity intervals.
6. Reconciliation query that detects missing, duplicate, and changed rows.
7. Read an `EXPLAIN (ANALYZE, BUFFERS)` plan and justify one improvement.

## Module 5: Computer/JVM fundamentals

Learn stack versus heap, garbage collection, references, threads, locks, caches, byte encoding, compression, serialization, classpaths, JARs, and why allocation/boxing/large object graphs matter. The goal is operational literacy, not JVM implementation expertise.

**Exercise:** Benchmark JSON, CSV, and Parquet for size, parse CPU, projection, and predicate filtering. Separate cold-cache and warm-cache runs.

## Module 6: Data formats and contracts

Compare CSV/JSON (human-friendly, weak schema), Avro/Protobuf (row/event serialization and schema evolution), and Parquet/ORC (columnar analytics). Learn compression, splittability, statistics, row groups, field IDs/names, backward/forward compatibility, and logical types/time zones.

**Project:** Build a CLI profiler that accepts CSV/JSON, validates a declared schema, quarantines bad records with reason codes, emits a summary, and exits non-zero above a configurable error threshold. Add tests and a README.

## Assessment

- 30% SQL practical
- 25% CLI project correctness and bounded memory
- 20% format benchmark and reasoning
- 15% Git/review hygiene
- 10% oral explanation of one failure path

Pass at 80%, with no section below 60%.

