# Convenience targets for the DataFusion course.

.PHONY: check build up down seed-kafka seed-es clean

# Type-check every module.
check:
	cargo check --workspace

# Build everything (binary targets).
build:
	cargo build --workspace

# Start external services (Postgres, Azurite, Kafka/Redpanda, Elasticsearch).
up:
	docker compose up -d

down:
	docker compose down

# Produce seed messages into the Kafka topic used by module 07.
seed-kafka:
	cargo run -p module-07-kafka -- --seed

# Index seed documents into Elasticsearch used by module 08.
seed-es:
	cargo run -p module-08-elasticsearch -- --seed

clean:
	cargo clean
