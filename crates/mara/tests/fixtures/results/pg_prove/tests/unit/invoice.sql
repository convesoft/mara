BEGIN;
SELECT plan(3);
SELECT pass('adds lines');
SELECT ok(1 / 0 = 1, 'divides');
SELECT ok(true, 'runs later');
SELECT * FROM finish();
ROLLBACK;
