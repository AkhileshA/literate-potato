# Scala for Data Engineering — Beginner to Advanced

This is a self-contained 8-week course. Work through lessons in order and type every example. A data engineer uses Scala to turn unreliable external data into clear, testable transformations. The goal is not clever syntax: it is code that is correct under bad input, change, and scale.

## Before lesson 1

Install a JDK and `sbt`, then use the included `starter-code` project. You need no Spark knowledge to begin. Run `sbt test` once the tools are installed.

## Unit 1 — Values, types, and expressions

Scala programs are made of expressions: every expression evaluates to a value. Prefer immutable `val`; use `var` only when local mutation makes a measured difference and cannot escape.

```scala
val source = "orders"
val attempt = 1
val nextAttempt = attempt + 1

def isValidOrderId(value: String): Boolean =
  value.nonEmpty && value.forall(_.isLetterOrDigit)
```

Types prevent a class of mistakes before the program runs. Common data-engineering types are `String`, `Int`, `Long`, `BigDecimal`, `Boolean`, `java.time.Instant`, `Option[A]`, `List[A]`, `Map[K, V]`, and case classes. Use `BigDecimal` for money; binary floating point can make `0.1 + 0.2` imprecise.

### Practice

1. Write `normalizeCountry` that trims, uppercases, and returns `None` for blank input.
2. Write `isPositiveAmount` using `BigDecimal`.
3. Explain why `val` does not make an object deeply immutable.

**Check:** Your country function must not return `Some("")`.

## Unit 2 — Functions and control flow

Functions take input and return output. A pure function has no observable side effect and always returns the same result for the same input. Pure code is easier to test and reuse.

```scala
def tax(amount: BigDecimal, rate: BigDecimal): BigDecimal = amount * rate

def priceBand(amount: BigDecimal): String =
  if (amount >= 1000) "high" else "standard"

def parseStatus(raw: String): String = raw.trim.toUpperCase match {
  case "NEW" | "PAID" | "REFUNDED" => raw.trim.toUpperCase
  case other => throw new IllegalArgumentException(s"unknown status: $other")
}
```

Do not use exceptions for routine dirty input. The final function is appropriate only at a trusted boundary or where rejection is truly exceptional. In data pipelines, return a value that represents failure.

### Practice

1. Write a pure `netAmount(gross, discount)` that never returns a negative amount.
2. Refactor a function that reads a file and transforms lines into two functions: an I/O boundary and a pure transformer.
3. Write a match that converts payment codes to a closed set of values.

## Unit 3 — Domain models with case classes and sealed traits

Use case classes for named records and sealed traits for a fixed family of alternatives. This makes invalid states harder to represent.

```scala
import java.time.Instant

final case class OrderId(value: String) extends AnyVal
final case class Money(amount: BigDecimal, currency: String)
final case class Order(id: OrderId, total: Money, createdAt: Instant)

sealed trait IngestResult
final case class Accepted(order: Order) extends IngestResult
final case class Rejected(raw: String, reasons: List[String]) extends IngestResult
```

`sealed` lets the compiler tell you when a match forgot a case. Model units explicitly: `eventTime` and `ingestionTime` are not interchangeable; neither are cents and dollars.

### Practice

Model `Created`, `Paid`, `Cancelled`, and `Refunded` order events. Include an event ID, order ID, event time, and source version. Decide which values must not be absent.

## Unit 4 — Collections: the core transformation toolkit

Most pipeline transformations can be practiced on local collections first.

```scala
val amounts = List(BigDecimal(10), BigDecimal(20), BigDecimal(-1))
val valid = amounts.filter(_ >= 0)
val withTax = valid.map(_ * BigDecimal("1.18"))
val total = withTax.foldLeft(BigDecimal(0))(_ + _)

val ordersByCustomer: Map[String, List[Order]] = orders.groupBy(_.customerId)
```

Know what each operation does:

- `map`: one input to one output.
- `flatMap`: one input to zero, one, or many outputs.
- `filter`: retains qualifying values.
- `foldLeft`: reduces values with an accumulator.
- `groupBy`: materializes all groups; expensive on large data and a useful warning sign in local code.
- `collect`: pattern-match plus transform only matching values.

### Join exercise without Spark

```scala
final case class Customer(id: String, country: String)
val countryByCustomer = customers.iterator.map(c => c.id -> c.country).toMap
val enriched = orders.flatMap(o => countryByCustomer.get(o.customerId).map(c => o -> c))
```

This is an inner join. For a left join retain every order and use `Option[String]` for country. Building a map is normally O(n); repeatedly scanning customers for each order is O(orders × customers).

### Practice

1. Deduplicate orders by ID, retaining the latest `(eventTime, ingestionTime)` pair.
2. Produce a left join of orders to customers and count missing customers.
3. Group valid payments by currency and sum them.
4. Explain why `List` is poor for repeated indexed access and why an `Iterator` helps with a large sequential input.

## Unit 5 — Missing values and errors

`Option[A]` models an optional value. Use `map`, `flatMap`, `getOrElse`, and pattern matching; avoid `.get`.

```scala
def nonBlank(value: String): Option[String] = Option(value).map(_.trim).filter(_.nonEmpty)

def parseAmount(value: String): Either[String, BigDecimal] =
  value.toBigDecimalOption
    .filter(_ >= 0)
    .toRight(s"amount must be a non-negative decimal: $value")
```

`Either[Error, A]` represents a computation that can fail with a useful reason. In standard Scala it normally reports the first failure. For row validation, sometimes you need all errors:

```scala
final case class RawOrder(id: String, amount: String, currency: String)

def validate(raw: RawOrder): List[String] = List(
  Option.when(raw.id.trim.isEmpty)("id is blank"),
  Option.when(raw.amount.toBigDecimalOption.forall(_ < 0))("amount is invalid"),
  Option.when(raw.currency.trim.length != 3)("currency must have 3 letters")
).flatten
```

### Practice

Create `parseRawOrder` that returns `Accepted` or `Rejected`. Preserve enough context to repair the record, but never log secret fields or whole sensitive payloads unnecessarily.

## Unit 6 — Classes, traits, and dependency boundaries

Use traits to define small capabilities and pass implementations at the edge. Do not create abstractions merely because a library can be mocked.

```scala
trait Clock { def now(): Instant }
trait OrderSink { def write(order: Order): Either[String, Unit] }

final class OrderService(clock: Clock, sink: OrderSink) {
  def persist(order: Order): Either[String, Unit] = sink.write(order)
}
```

The service can be unit-tested with a fake sink. A real JDBC, Kafka, or blob client stays at the edge, where retries, configuration, and resource lifecycle are explicit.

## Unit 7 — Generics and type classes (practical level)

Generics let code work with a type parameter: `Option[A]`, `List[A]`, `Either[E, A]`. Type classes are a way to supply behavior for a type, such as ordering.

```scala
def latest[A](values: List[A])(implicit ordering: Ordering[A]): Option[A] =
  values.reduceOption(ordering.max)
```

Learn to read `using`, `given`, and extension methods, but keep your first production jobs straightforward. Prefer explicit domain logic over advanced type machinery that the team cannot maintain.

## Unit 8 — Laziness, iterators, and memory

Collections such as `List` contain all elements. An `Iterator` yields elements as requested. This matters when reading large files:

```scala
def countValid(lines: Iterator[String]): Long =
  lines.count(line => line.split(",", -1).length == 5)
```

An iterator is single-use. Do not call `toList` on a production-scale iterator. In Spark, the analogous risk is `collect()` moving a distributed dataset to the driver.

## Unit 9 — Concurrency without self-inflicted outages

Threads and `Future` are useful for bounded I/O orchestration, not as a substitute for Spark parallelism. Never create thousands of futures or a new client per element.

```scala
import scala.concurrent.{ExecutionContext, Future}
def fetchOne(id: String)(implicit ec: ExecutionContext): Future[String] = Future(id)
```

Know: execution contexts are thread pools; blocking calls consume threads; failures must be observed; ordering is not guaranteed; timeouts and cancellation need explicit design. In a Spark executor, partition-level batching and bounded clients are usually safer than futures inside every task.

## Unit 10 — Testing

Use unit tests for pure logic, integration tests for real systems, and property tests for invariants. Test edge cases: blank/null, bad number, duplicate, invalid timestamp, time zone, negative money, overflow, empty input, and retry.

```scala
test("nonBlank removes whitespace") {
  assert(nonBlank("  us ").contains("us"))
  assert(nonBlank("  ").isEmpty)
}
```

Useful invariants: deduplication is idempotent; a valid transformation does not create a negative amount; output keys are unique; a second run with same input yields the same output.

## Unit 11 — Scala in Spark

Spark sends closures and required data to executors. Keep transformations serializable and do not capture non-serializable services, open connections, or huge driver-side objects.

Bad pattern:

```scala
val connection = makeDatabaseConnection()
df.foreach(row => connection.execute(row)) // connection is captured; one write per row
```

Better: use a connector or `foreachPartition`, create a bounded resource once per partition, batch writes, close it reliably, and design an idempotent sink. DataFrame built-in functions remain the default over typed per-row logic.

## Final project — Order ingestion library

Build a library that accepts raw order rows and produces valid/rejected records.

Required features:

1. Explicit domain types and validation errors.
2. Deterministic deduplication by business ID and version/timestamp.
3. Currency aggregation with `BigDecimal`.
4. Unit tests for all edge cases above.
5. A small command-line or test fixture demonstrating input/output.
6. A README explaining assumptions, complexity, and idempotency.

### Graduation test

You are ready for Spark when you can explain, without notes: immutable versus mutable state; `map` versus `flatMap`; `Option` versus `Either`; why money is decimal; why `collect()`/`toList` is dangerous at scale; how a closure reaches an executor; and how you would test a replay-safe transformation.
