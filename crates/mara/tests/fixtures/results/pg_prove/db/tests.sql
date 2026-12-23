CREATE SCHEMA app;
CREATE FUNCTION app.setup_invoice() RETURNS SETOF text LANGUAGE sql AS $$ SELECT ok(true, 'in setup') $$;
CREATE FUNCTION app.test_total() RETURNS SETOF text LANGUAGE plpgsql AS $$
BEGIN
  RETURN NEXT is(1 + 1, 2, 'adds lines');
  RETURN NEXT pass();
END $$;
CREATE FUNCTION app.test_tax() RETURNS SETOF text LANGUAGE sql AS $$ SELECT fail('adds tax') $$;
CREATE FUNCTION app.test_stops() RETURNS SETOF text LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'stopped'; END $$;
CREATE FUNCTION app.test_helper(a int) RETURNS SETOF text LANGUAGE sql AS $$ SELECT pass('no test') $$;
