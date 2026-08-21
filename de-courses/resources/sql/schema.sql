CREATE TABLE customers (
  customer_id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  external_key text NOT NULL UNIQUE,
  email text,
  created_at timestamptz NOT NULL DEFAULT current_timestamp
);

CREATE TABLE orders (
  order_id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  external_key text NOT NULL,
  customer_id bigint NOT NULL REFERENCES customers(customer_id),
  status text NOT NULL CHECK (status IN ('CREATED', 'PAID', 'CANCELLED', 'REFUNDED')),
  amount numeric(18,2) NOT NULL CHECK (amount >= 0),
  currency char(3) NOT NULL,
  event_time timestamptz NOT NULL,
  ingestion_time timestamptz NOT NULL DEFAULT current_timestamp,
  source_version bigint NOT NULL,
  UNIQUE (external_key, source_version)
);

CREATE INDEX orders_customer_event_idx ON orders (customer_id, event_time DESC);
CREATE INDEX orders_event_brin_idx ON orders USING brin (event_time);

CREATE TABLE order_events (
  event_id uuid PRIMARY KEY,
  order_external_key text NOT NULL,
  event_type text NOT NULL,
  event_time timestamptz NOT NULL,
  ingestion_time timestamptz NOT NULL DEFAULT current_timestamp,
  payload jsonb NOT NULL
);

