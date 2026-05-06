CREATE TYPE transaction_status AS ENUM (
  'PENDING',
  'PROCESSING',
  'SUCCESS',
  'FAILED',
  'CANCELLED'
);

CREATE TYPE transaction_type AS ENUM (
  'P2P',
  'DEPOSIT',
  'WITHDRAWAL',
  'GATEWAY'
);

CREATE TABLE IF NOT EXISTS transactions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  idempotency_key UUID NOT NULL UNIQUE,
  source_wallet_id UUID,
  destination_wallet_id UUID,
  amount BIGINT NOT NULL DEFAULT 0 CHECK (amount >= 0),
  type transaction_type NOT NULL,
  status transaction_status NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

  CONSTRAINT chk_wallets CHECK (
    (type = 'P2P' AND source_wallet_id IS NOT NULL AND destination_wallet_id IS NOT NULL)
    OR (type = 'DEPOSIT' AND destination_wallet_id IS NOT NULL)
    OR (type = 'WITHDRAWAL' AND source_wallet_id IS NOT NULL)
    OR (type = 'GATEWAY')
  )
);

CREATE TRIGGER update_wallets_updated_at
BEFORE UPDATE ON transactions
FOR EACH ROW
EXECUTE PROCEDURE update_updated_at();
