package course

import org.apache.spark.sql.{DataFrame, Dataset, SparkSession}
import org.apache.spark.sql.functions._
import org.apache.spark.sql.types.DecimalType

object OrderPipeline {
  final case class Order(
      orderId: String,
      customerId: String,
      amount: BigDecimal,
      currency: String,
      eventTime: java.sql.Timestamp,
      ingestionTime: java.sql.Timestamp
  )

  /** Pure relational transformation: deterministic latest-record selection and aggregation. */
  def dailyRevenue(orders: DataFrame): DataFrame = {
    val latest = orders
      .withColumn(
        "winner",
        row_number().over(
          org.apache.spark.sql.expressions.Window
            .partitionBy("orderId")
            .orderBy(col("eventTime").desc, col("ingestionTime").desc)
        )
      )
      .where(col("winner") === 1)

    latest
      .where(col("amount") >= lit(0) && col("currency").isNotNull)
      .groupBy(to_date(col("eventTime")).as("eventDate"), col("currency"))
      .agg(
        sum(col("amount")).cast(DecimalType(38, 2)).as("revenue"),
        count(lit(1)).as("orderCount")
      )
  }

  def main(args: Array[String]): Unit = {
    require(args.length == 2, "usage: OrderPipeline <input-parquet> <output-parquet>")
    val spark = SparkSession.builder().appName("order-pipeline").getOrCreate()
    try {
      val input = spark.read.parquet(args(0))
      val output = dailyRevenue(input)
      output.explain("formatted")
      output.write.mode("overwrite").partitionBy("eventDate").parquet(args(1))
    } finally spark.stop()
  }
}

