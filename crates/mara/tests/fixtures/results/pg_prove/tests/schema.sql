BEGIN;
SELECT plan(3);
CREATE FUNCTION public.total(bigint) RETURNS bigint LANGUAGE sql AS $$ SELECT $1 $$;
SELECT function_returns('public', 'total', ARRAY['bigint'], 'numeric');
SELECT ok(true, format('%s', 'numeric'));
SELECT -- a comment before the assertion
  ok(true, 'says why');
SELECT * FROM finish();
ROLLBACK;
