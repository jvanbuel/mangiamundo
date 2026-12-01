-- The country an area lies in (ISO 3166-1 alpha-2), so it can be widened to that
-- country. Areas cached before it go by the last part of their detail ("..., Belgium")
-- until they are cached again.
ALTER TABLE areas ADD COLUMN country TEXT;
