# Scala Core Labs: Learn by Building

Work through this file with the project in `starter-code`. Every exercise has a purpose, an implementation target, and a check. Do not move on until the check passes.

## Lab 1 — From text to trusted values

External data is text. Your first job is to turn it into trusted domain values without hiding errors.

```scala
import java.time.Instant

final case class RawPayment(id: String, amount: String, currency: String, occurredAt: String)
final case class Payment(id: String, amount: BigDecimal, currency: String, occurredAt: Instant)
final case class ValidationError(field: String, message: String)
```

`RawPayment` is untrusted. `Payment` is trusted. This separation prevents code farther downstream from repeatedly asking whether amount is numeric or whether the timestamp parsed.

### Step 1: normalise inputs

```scala
def required(field: String, value: String): Either[ValidationError, String] =
  Option(value).map(_.trim).filter(_.nonEmpty)
    .toRight(ValidationError(field, "must be present"))

def parseMoney(field: String, value: String): Either[ValidationError, BigDecimal] =
  required(field, value).flatMap { clean =>
    clean.toBigDecimalOption
      .filter(_ >= 0)
      .toRight(ValidationError(field, "must be a non-negative decimal"))
  }
```

`Either` is right-biased: `flatMap` continues only after success. Notice that an error identifies the field and the rule. `Option` is appropriate for absence; `Either` is better once callers need a reason.

### Step 2: parse a complete record

```scala
def parseInstant(field: String, value: String): Either[ValidationError, Instant] =
  required(field, value).flatMap { clean =>
    try Right(Instant.parse(clean))
    catch { case _: java.time.format.DateTimeParseException =>
      Left(ValidationError(field, "must be ISO-8601 UTC, for example 2026-08-19T10:15:30Z"))
    }
  }

def parsePayment(raw: RawPayment): Either[List[ValidationError], Payment] = {
  val id = required("id", raw.id)
  val amount = parseMoney("amount", raw.amount)
  val currency = required("currency", raw.currency).filterOrElse(_.matches("[A-Z]{3}"), ValidationError("currency", "must be 3 uppercase letters"))
  val occurred = parseInstant("occurred_at", raw.occurredAt)
  val errors = List(id.left.toOption, amount.left.toOption, currency.left.toOption, occurred.left.toOption).flatten
  if (errors.nonEmpty) Left(errors)
  else Right(Payment(id.toOption.get, amount.toOption.get, currency.toOption.get, occurred.toOption.get))
}
```

The `get` calls above are safe only because the preceding `errors.nonEmpty` condition proves all values are `Right`; a production refactor should use a validation library or pattern matching to make this proof clearer.

### Exercises

1. Reject a currency of `USD ` only after normalising it to `USD`.
2. Add a maximum amount of 10 million. Explain why a technical type constraint is not enough for a business limit.
3. Add a `sourceSystem` field and include it in every validation error.
4. Decide whether an absent `optionalNote` should be `None` or a validation error.

**Check:** Create tests for null, blank, `-1`, `1.001`, malformed timestamp, duplicate ID, and a valid record. Explain the desired decimal-scale rule; do not silently round money without a business decision.

## Lab 2 — Transforming collections correctly

```scala
val payments: Vector[Payment] = Vector(/* fixtures */)
val usd = payments.filter(_.currency == "USD")
val cents = usd.map(p => (p.id, (p.amount * 100).toLong))
val total = usd.map(_.amount).foldLeft(BigDecimal(0))(_ + _)
```

`map` preserves the number of items. `flatMap` does not:

```scala
def splitTags(line: String): List[String] = line.split(",").toList.map(_.trim).filter(_.nonEmpty)
val tags: List[String] = List("spark,kafka", "", "hdfs").flatMap(splitTags)
```

### Build a deterministic deduplicator

Events frequently repeat. Define the winner before coding it.

```scala
final case class VersionedPayment(payment: Payment, version: Long, ingestedAt: Instant)

def newest(a: VersionedPayment, b: VersionedPayment): VersionedPayment =
  Ordering.Tuple2[Long, Instant].max((a.version, a.ingestedAt), (b.version, b.ingestedAt)) match {
    case (v, t) if v == a.version && t == a.ingestedAt => a
    case _ => b
  }

def deduplicate(rows: Iterable[VersionedPayment]): Map[String, VersionedPayment] =
  rows.foldLeft(Map.empty[String, VersionedPayment]) { (result, row) =>
    result.updatedWith(row.payment.id) {
      case None => Some(row)
      case Some(existing) => Some(newest(existing, row))
    }
  }
```

This is a local teaching implementation. It holds the resulting key set in memory. In Spark, the same logical operation requires data with the same ID to meet at a shuffle/window or a state store.

### Exercises

1. Implement a left join from payments to a customer map. Emit an `UnknownCustomer` reason rather than dropping unmatched records.
2. Write `groupMapReduce` logic to sum payment amount by `(currency, date)`.
3. Prove deduplication is idempotent: `deduplicate(deduplicate(input).values) == deduplicate(input)`.
4. Benchmark repeated `List.find` joins versus a prebuilt `Map` on 100,000 rows. State Big-O and measured outcome.

## Lab 3 — Time: the source of expensive bugs

Always distinguish these:

- **event time:** when the business event happened;
- **ingestion time:** when your system received it;
- **processing time:** when this program handled it;
- **business date:** a reporting calendar concept, often in a local zone.

```scala
import java.time.{Instant, ZoneId}
import java.time.format.DateTimeFormatter

val india = ZoneId.of("Asia/Kolkata")
val businessDate = DateTimeFormatter.ISO_LOCAL_DATE
  .withZone(india)
  .format(Instant.parse("2026-08-19T20:00:00Z"))
```

Use `Instant` for moments. Use `LocalDate` for a date without time. Do not store a local wall-clock time without a zone if it must be converted unambiguously later.

### Exercises

1. Given three events with event times on either side of midnight in `Asia/Kolkata`, group them by business date.
2. Write a test that proves the same instant has different dates in UTC and a chosen business zone.
3. Design a late-event rule: event occurs Monday but arrives Thursday. Which reporting day changes, and what output needs correction?

## Lab 4 — Files, resources, and streaming input

An open file, socket, database connection, or HTTP response is a resource. It must be closed even on failure.

```scala
import scala.util.Using
import scala.io.Source

def readLines(path: String): Either[Throwable, Iterator[String]] =
  Using(Source.fromFile(path)) { source =>
    // Do not return source.getLines(): source closes before caller consumes it.
    source.getLines().toVector.iterator
  }.toEither
```

The example safely returns data but reads all lines into memory. For a large file, consume the iterator inside `Using`, writing output incrementally. Resource lifetime must outlast use.

### Build

Write `processFile(path, sink)` that:

1. opens a CSV file;
2. reads one line at a time;
3. parses/validates it;
4. writes accepted and rejected rows to separate sinks;
5. closes all resources even after a bad row or sink error;
6. returns counts and a failure when the error threshold is exceeded.

**Check:** Run it on a file containing one million generated lines without calling `readAllLines`, `toList`, or `toVector` for the full input.

## Lab 5 — Tests that make refactoring safe

Unit tests verify a small behavior. Integration tests verify a real boundary. Properties verify rules over many generated values.

```scala
import org.scalatest.funsuite.AnyFunSuite

class PaymentSpec extends AnyFunSuite {
  test("amount parser rejects negatives") {
    assert(parseMoney("amount", "-0.01").isLeft)
  }

  test("deduplication keeps larger version") {
    // Construct two rows with same ID and assert winner version.
  }
}
```

Required test matrix:

| Condition | Example |
|---|---|
| valid boundary | 0, maximum amount, epoch instant |
| malformed | nonnumeric amount, broken date |
| absence | null, blank, missing optional field |
| duplicate | same key/version and same key/newer version |
| temporal | zone boundary and late event |
| replay | identical input run twice |
| scale | iterator/bounded-memory behavior |

## Lab 6 — Concurrency and bounded I/O

For CPU transformations, Scala collections or Spark owns the parallelism. For I/O, use a bounded execution context and never fan out one future per unbounded record.

```scala
import java.util.concurrent.Executors
import scala.concurrent.{ExecutionContext, Future}

val executor = Executors.newFixedThreadPool(8)
implicit val ec: ExecutionContext = ExecutionContext.fromExecutorService(executor)

def fetchMetadata(id: String): Future[Either[String, String]] = Future {
  // Call a real service only with a timeout and bounded retry policy.
  Right(id)
}
```

Shut the executor down when the application ends. An I/O timeout is not magically enforced by `Future`; configure it in the HTTP/JDBC client. Retry only idempotent operations or include an idempotency key.

### Final build — library quality gate

Implement a small `ingestion-core` package with parsing, validation, deduplication, metrics, and file processing. Your submission passes when:

- no `.get` is used on external data;
- all resources close on every branch;
- the data model distinguishes raw/trusted/rejected rows;
- duplicate and replay behavior are documented and tested;
- money/time behavior is explicit;
- code compiles and `sbt test` passes.

