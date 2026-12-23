BEGIN;
SELECT no_plan();
SELECT ok(true, 'needs no number');
SELECT * FROM finish();
ROLLBACK;
