-- Seed data for the PostgreSQL module (05-postgres).
CREATE TABLE IF NOT EXISTS companies (
    id   SERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    sector VARCHAR(50),
    employees INT,
    revenue NUMERIC(12, 2)
);

INSERT INTO companies (name, sector, employees, revenue) VALUES
    ('Acme Analytics',  'Software', 420, 85000000.00),
    ('Northwind Foods','Retail',   1200, 210000000.00),
    ('Globex Corp',    'Logistics', 360, 54000000.00),
    ('Initech',        'Software',  150, 12000000.00),
    ('Hooli',          'Cloud',    5200, 980000000.00)
ON CONFLICT DO NOTHING;

CREATE TABLE IF NOT EXISTS sales (
    id         SERIAL PRIMARY KEY,
    company_id INT REFERENCES companies(id),
    region     VARCHAR(50),
    amount     NUMERIC(12, 2),
    sold_at    TIMESTAMP DEFAULT now()
);

INSERT INTO sales (company_id, region, amount) VALUES
    (1, 'EMEA', 12500.00),
    (1, 'NA',   22000.50),
    (2, 'NA',   45000.00),
    (2, 'APAC', 18000.75),
    (3, 'EMEA',  9900.00),
    (4, 'NA',    5100.00),
    (5, 'APAC', 76000.00),
    (5, 'EMEA', 61000.25)
ON CONFLICT DO NOTHING;
