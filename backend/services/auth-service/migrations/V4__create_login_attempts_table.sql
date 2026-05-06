CREATE TABLE IF NOT EXISTS login_attempts (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  credential_id UUID REFERENCES credentials(id) ON DELETE CASCADE,
  attempted_at TIMESTAMPTZ DEFAULT NOW(),
  success BOOLEAN NOT NULL,
  ip_address INET,
  user_agent TEXT
);

CREATE INDEX IF NOT EXISTS login_attempts_credential_id_idx ON login_attempts(credential_id);
