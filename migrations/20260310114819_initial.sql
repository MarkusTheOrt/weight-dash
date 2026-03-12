-- Add migration script here

CREATE TABLE IF NOT EXISTS images(
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  href TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS weights(
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  weight REAL NOT NULL,
  image UUID REFERENCES images(id) ON DELETE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
