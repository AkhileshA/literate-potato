ThisBuild / scalaVersion := "2.13.16"
ThisBuild / organization := "course.local"
ThisBuild / version := "0.1.0"

lazy val sparkVersion = "4.0.1"

lazy val root = (project in file("."))
  .settings(
    name := "de-course-starter",
    libraryDependencies ++= Seq(
      "org.apache.spark" %% "spark-sql" % sparkVersion,
      "org.scalatest" %% "scalatest" % "3.2.19" % Test
    ),
    Test / fork := true,
    Test / parallelExecution := false
  )

// This is a learning baseline, not a universal production matrix.
// Align JDK, Scala binary version, Spark and connectors with the target platform.

