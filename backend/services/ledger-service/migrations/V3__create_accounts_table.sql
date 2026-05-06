CREATE TYPE account_type AS ENUM (
  'USER',
  'FUNDING',
  'TREASURY',
  'CLEARING'
);

CREATE TABLE IF NOT EXISTS accounts (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(255),
  wallet_id UUID,
  account_id NUMERIC(39) NOT NULL,
  ledger_id BIGINT NOT NULL REFERENCES ledgers(id) ON DELETE RESTRICT,
  type account_type NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

  UNIQUE(account_id, ledger_id),

  CONSTRAINT chk_wallets CHECK (
    (type = 'USER' AND wallet_id IS NOT NULL)
    OR (type != 'USER')
  )
);

CREATE UNIQUE INDEX accounts_wallet_id_unique
ON accounts (wallet_id)
WHERE wallet_id IS NOT NULL;

CREATE TRIGGER update_credentials_updated_at
BEFORE UPDATE ON accounts
FOR EACH ROW
EXECUTE PROCEDURE update_updated_at();

INSERT INTO accounts (name, account_id, ledger_id, type)
VALUES
  ('topup_funding_usd', 2148814338686156871375867394683743444, 1, 'FUNDING')
ON CONFLICT (account_id, ledger_id) DO NOTHING;
