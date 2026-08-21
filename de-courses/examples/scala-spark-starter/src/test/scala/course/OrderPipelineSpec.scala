package course

import java.sql.Timestamp
import org.apache.spark.sql.SparkSession
import org.scalatest.BeforeAndAfterAll
import org.scalatest.funsuite.AnyFunSuite

class OrderPipelineSpec extends AnyFunSuite with BeforeAndAfterAll {
  private var spark: SparkSession = _

  override def beforeAll(): Unit = {
    spark = SparkSession.builder()
      .master("local[2]")
      .appName("OrderPipelineSpec")
      .config("spark.ui.enabled", "false")
      .config("spark.sql.session.timeZone", "UTC")
      .getOrCreate()
  }

  override def afterAll(): Unit = if (spark != null) spark.stop()

  test("dailyRevenue keeps deterministic latest order version") {
    val session = spark
    import session.implicits._
    val rows = Seq(
      OrderPipeline.Order("o1", "c1", BigDecimal("10.00"), "USD", Timestamp.valueOf("2026-01-01 10:00:00"), Timestamp.valueOf("2026-01-01 10:01:00")),
      OrderPipeline.Order("o1", "c1", BigDecimal("12.00"), "USD", Timestamp.valueOf("2026-01-01 11:00:00"), Timestamp.valueOf("2026-01-01 11:01:00")),
      OrderPipeline.Order("o2", "c2", BigDecimal("3.50"), "USD", Timestamp.valueOf("2026-01-01 09:00:00"), Timestamp.valueOf("2026-01-01 09:01:00"))
    ).toDF()

    val result = OrderPipeline.dailyRevenue(rows).collect().head
    assert(result.getAs[Long]("orderCount") == 2L)
    assert(result.getAs[java.math.BigDecimal]("revenue") == new java.math.BigDecimal("15.50"))
  }
}
