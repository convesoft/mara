BEGIN;
\i db/tests.sql
SELECT * FROM runtests('app'::name);
ROLLBACK;
