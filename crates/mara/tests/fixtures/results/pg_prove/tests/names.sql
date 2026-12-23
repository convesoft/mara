BEGIN;
SELECT plan(6);
-- The message has four characters and five bytes, as many as an error code.
SELECT throws_ok('SELECT 1', 'café', 'needs a name');
SELECT ok(true, format('%s', 'needs a name'));
SELECT ok(true, 'checks # TODO items');
SELECT todo('later', 1);
SELECT ok(true, 'trims ');
SELECT ok(1 / 0 = 1, 'checks');
SELECT ok(true, 'trims');
SELECT * FROM finish();
ROLLBACK;
