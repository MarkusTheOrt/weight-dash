-- Add migration script here
CREATE TABLE IF NOT EXISTS users(
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  username TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

ALTER TABLE weights
ADD COLUMN user_id UUID REFERENCES users(id) ON DELETE CASCADE;
