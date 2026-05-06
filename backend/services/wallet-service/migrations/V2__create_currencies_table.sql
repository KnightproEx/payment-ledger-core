CREATE TABLE IF NOT EXISTS currencies (
  code VARCHAR(3) PRIMARY KEY,
  name TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO currencies (code, name)
VALUES
  ('USD', 'US Dollar'),
  ('EUR', 'Euro'),
  ('SGD', 'Singapore Dollar'),
  ('MYR', 'Malaysian Ringgit')
ON CONFLICT (code) DO NOTHING;
