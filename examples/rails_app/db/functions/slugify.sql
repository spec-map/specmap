CREATE OR REPLACE FUNCTION slugify(input text) RETURNS text AS $$
  SELECT trim(both '-' from regexp_replace(lower(input), '[^a-z0-9]+', '-', 'g'))
$$ LANGUAGE SQL IMMUTABLE;
