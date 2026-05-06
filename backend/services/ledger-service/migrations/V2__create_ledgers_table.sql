CREATE TABLE IF NOT EXISTS ledgers (
  id BIGINT PRIMARY KEY,
  currency_code VARCHAR(3) NOT NULL UNIQUE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO ledgers (id, currency_code)
VALUES
  (1, 'USD'),
  (2, 'EUR'),
  (3, 'SGD'),
  (4, 'MYR')
ON CONFLICT (id) DO NOTHING;
