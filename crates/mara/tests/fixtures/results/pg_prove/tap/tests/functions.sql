# Subtest: app.test_helper()
    ok 1 - in setup
    # Test died: 42883: function app.test_helper() does not exist
    #         HINT:       No function matches the given name and argument types. You might need to add explicit type casts.
    #         CONTEXT:
    #             PL/pgSQL function _runner(text[],text[],text[],text[],text[]) line 62 at FOR over EXECUTE statement
    #             SQL function "runtests" statement 1
    #             SQL function "runtests" statement 1
not ok 1 - app.test_helper
# Failed test 1: "app.test_helper"
# Subtest: app.test_stops()
    ok 1 - in setup
    # Test died: P0001: stopped
    #         CONTEXT:
    #             PL/pgSQL function app.test_stops() line 1 at RAISE
    #             PL/pgSQL function _runner(text[],text[],text[],text[],text[]) line 62 at FOR over EXECUTE statement
    #             SQL function "runtests" statement 1
    #             SQL function "runtests" statement 1
not ok 2 - app.test_stops
# Failed test 2: "app.test_stops"
# Subtest: app.test_tax()
    ok 1 - in setup
    not ok 2 - adds tax
    # Failed test 2: "adds tax"
    1..2
    # Looks like you failed 1 test of 2
not ok 3 - app.test_tax
# Failed test 3: "app.test_tax"
# Subtest: app.test_total()
    ok 1 - in setup
    ok 2 - adds lines
    ok 3
    1..3
ok 4 - app.test_total
1..4
# Looks like you failed 3 tests of 4
