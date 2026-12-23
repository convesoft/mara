-- Rolled back, so that the tests leave nothing behind.
BEGIN;
SELECT plan(11);
CREATE TABLE invoice (id int, note text DEFAULT 'SELECT ok(true, ''in a default'')');
SELECT has_table('invoice');
SELECT is(2 + 2, 4, 'adds lines');
SELECT is(2 + 2, 5, 'adds tax');
SELECT ok(true, 'repeated');
SELECT ok(false, 'repeated');
SELECT skip('no network', 1);
SELECT todo('next release', 1);
SELECT ok(false, 'rounds');
SELECT is(1, 1, 'customer''s #1 total');
SELECT is(1, 1, format('total of %s', 1));
WITH totals (sum) AS (VALUES (1), (2))
SELECT ok(sum > 0, 'every total is positive') FROM totals;
SELECT * FROM finish();
ROLLBACK;
