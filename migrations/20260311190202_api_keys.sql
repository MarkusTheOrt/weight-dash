-- Add migration script here
ALTER TABLE weights
ALTER COLUMN user_id SET NOT NULL; -- After I did some backfill we can now change this to non-null.

CREATE TABLE IF NOT EXISTS api_keys(
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  key_hash TEXT NOT NULL,
  prefix TEXT NOT NULL,
  expires_at TIMESTAMPTZ,
  last_used  TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
