//! Markers in SQL files, owned by the statements that `queries/postgres/tags.scm` finds with the
//! released grammar, which `code add` pins.

use std::fs;

use serde_json::{Value, json};

use crate::grammar_server::{GrammarServer, fixture};
use crate::{Mcp, Project};

const MIGRATION: &str = r#"\set ON_ERROR_STOP on
BEGIN;
-- @mara implements REQ-LOGIN
CREATE TABLE IF NOT EXISTS billing.invoice (
  id bigint PRIMARY KEY,
  -- @mara implements REQ-AUDIT
  note text DEFAULT '
-- @mara implements REQ-LOGIN
' -- @mara implements REQ-AUDIT
);
/* The unpaid ones.
 * @mara implements REQ-LOGIN
 */
create or replace view "Billing"."Open Invoice" as select '-- @mara implements REQ-LOGIN' as note;
-- @mara implements REQ-LOGIN
CREATE FUNCTION billing.total(a int) RETURNS int LANGUAGE plpgsql AS $body$
BEGIN
  -- @mara implements REQ-LOGIN
  RETURN a; -- It's $$ quoted.
END
$body$;
-- @mara implements REQ-LOGIN
CREATE FUNCTION billing.total(a text) RETURNS int LANGUAGE sql AS $$ SELECT 1 $$;
-- @mara implements REQ-LOGIN
CREATE PROCEDURE close_all() LANGUAGE sql BEGIN ATOMIC
  -- @mara implements REQ-AUDIT
  SELECT 1;
END;
-- @mara implements REQ-LOGIN
INSERT INTO billing.invoice VALUES (1, '-- @mara implements REQ-LOGIN');
COMMIT;
"#;

/// Statements that own the marker above them, with the name of each. The test also puts a comment
/// before each name.
const OWNERS: &[(&str, &str)] = &[
    ("CREATE TABLE plain (id int)", "plain"),
    (
        "CREATE TABLE p1 PARTITION OF billing.p FOR VALUES IN (1)",
        "p1",
    ),
    ("CREATE TABLE a.b AS SELECT 1", "a.b"),
    ("CREATE TABLE a.e AS EXECUTE plan", "a.e"),
    ("CREATE FOREIGN TABLE a.f (id int) SERVER s", "a.f"),
    ("ALTER TABLE a.b ADD CHECK (id > 0)", "a.b"),
    ("ALTER TABLE IF EXISTS ONLY a.b DROP COLUMN c", "a.b"),
    ("CREATE MATERIALIZED VIEW a.m AS SELECT 1", "a.m"),
    ("CREATE SEQUENCE a.s", "a.s"),
    ("CREATE UNIQUE INDEX i1 ON a.b (id)", "i1"),
    (
        "CREATE INDEX CONCURRENTLY IF NOT EXISTS i2 ON a.b (id)",
        "i2",
    ),
    ("CREATE AGGREGATE a.g(int) (sfunc = f, stype = int)", "a.g"),
    ("CREATE TYPE a.mood AS ENUM ('ok')", "a.mood"),
    (
        "CREATE DOMAIN a.amount AS int CHECK (value > 0)",
        "a.amount",
    ),
    (
        "CREATE TRIGGER t1 BEFORE UPDATE ON a.b FOR EACH ROW EXECUTE FUNCTION f()",
        "t1",
    ),
    (
        "CREATE CONSTRAINT TRIGGER t2 AFTER UPDATE ON a.b FOR EACH ROW EXECUTE FUNCTION f()",
        "t2",
    ),
    (
        "CREATE EVENT TRIGGER t3 ON ddl_command_start EXECUTE FUNCTION f()",
        "t3",
    ),
    ("CREATE POLICY own ON a.b USING (true)", "own"),
    ("CREATE RULE r AS ON INSERT TO a.b DO INSTEAD NOTHING", "r"),
    ("CREATE SCHEMA IF NOT EXISTS billing", "billing"),
    ("CREATE SCHEMA ledger AUTHORIZATION alice", "ledger"),
    ("CREATE SCHEMA AUTHORIZATION alice", "alice"),
    ("CREATE SCHEMA IF NOT EXISTS AUTHORIZATION bob", "bob"),
    ("CREATE EXTENSION IF NOT EXISTS pgtap", "pgtap"),
    ("CREATE STATISTICS st1 (dependencies) ON a, b FROM t", "st1"),
    (
        "CREATE STATISTICS IF NOT EXISTS a.st2 ON a, b FROM t",
        "a.st2",
    ),
    ("CREATE ASSERTION a1 CHECK (true)", "a1"),
    (
        "CREATE OPERATOR a.=== (leftarg = int, function = f)",
        "a.===",
    ),
    (
        "CREATE OPERATOR CLASS a.ops FOR TYPE int USING btree AS STORAGE int",
        "a.ops",
    ),
    ("CREATE OPERATOR FAMILY a.fam USING btree", "a.fam"),
    ("CREATE COLLATION a.c1 (locale = 'C')", "a.c1"),
    ("CREATE COLLATION IF NOT EXISTS a.c2 FROM a.c1", "a.c2"),
    ("CREATE TEXT SEARCH PARSER a.ts1 (start = f)", "a.ts1"),
    (
        "CREATE TEXT SEARCH DICTIONARY a.ts2 (template = x)",
        "a.ts2",
    ),
    ("CREATE TEXT SEARCH TEMPLATE a.ts3 (lexize = f)", "a.ts3"),
    ("CREATE TEXT SEARCH CONFIGURATION a.ts4 (copy = x)", "a.ts4"),
    (
        "CREATE CONVERSION a.conv FOR 'UTF8' TO 'LATIN1' FROM a.f",
        "a.conv",
    ),
    ("CREATE LANGUAGE plpython3u", "plpython3u"),
    ("CREATE ACCESS METHOD am TYPE TABLE HANDLER f", "am"),
    ("CREATE FOREIGN DATA WRAPPER fdw", "fdw"),
    ("CREATE SERVER s1 FOREIGN DATA WRAPPER fdw", "s1"),
    (
        "CREATE SERVER IF NOT EXISTS s2 FOREIGN DATA WRAPPER fdw",
        "s2",
    ),
    ("CREATE PUBLICATION pub FOR ALL TABLES", "pub"),
    (
        "CREATE SUBSCRIPTION sub CONNECTION 'x' PUBLICATION pub",
        "sub",
    ),
    ("CREATE DATABASE db", "db"),
    ("CREATE TABLESPACE ts LOCATION '/x'", "ts"),
    ("CREATE ROLE reader LOGIN", "reader"),
    ("CREATE USER bob", "bob"),
    ("CREATE GROUP devs", "devs"),
];

/// Statements whose marker is the file's.
const FILE: &[&str] = &[
    "CREATE INDEX ON a.b (id)",
    "CREATE STATISTICS ON a, b FROM t",
    "CREATE SCHEMA AUTHORIZATION CURRENT_USER",
    "CREATE CAST (int AS text) WITHOUT FUNCTION",
    "ALTER TABLE a.b RENAME TO c",
    "DROP TABLE a.b",
    "COMMENT ON TABLE a.b IS 'invoices'",
    "GRANT SELECT ON a.b TO reader",
    "UPDATE a.b SET id = 2",
    "SELECT 1",
    "DO $$ BEGIN NULL; END $$",
];

/// The code links of REQ-LOGIN or REQ-AUDIT in `path`: the location's line and declaration, and the
/// marker's line.
fn links(mcp: &mut Mcp, id: &str, path: &str) -> Vec<(u64, Option<String>, u64)> {
    let mut found = Vec::new();
    let mut page = json!({"node": id, "limit": 100});
    loop {
        let result = mcp.call("relation_list", page.clone());
        for connection in result["connections"].as_array().unwrap() {
            let code = &connection["neighbour"];
            if code["path"] == path {
                found.push((
                    code["line"].as_u64().unwrap(),
                    code["declaration"].as_str().map(str::to_owned),
                    connection["source"]["line"].as_u64().unwrap(),
                ));
            }
        }
        if result["next_cursor"].is_null() {
            return found;
        }
        page["cursor"] = result["next_cursor"].clone();
    }
}

fn at(line: u64, declaration: Option<&str>, source: u64) -> (u64, Option<String>, u64) {
    (line, declaration.map(str::to_owned), source)
}

// @mara verifies REQ-CODE-MARKER-LINKS
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn a_statement_owns_its_markers_and_quoted_text_holds_none() {
    let mut project = Project::new();
    let server = GrammarServer::start();
    let (wasm, tags, version) = fixture("postgres");
    server.serve_grammar("postgres", version, wasm, tags);
    let from = ["--repository", &server.url(), "--version", version];
    project.json(&[&["code", "add", "postgres"], &from[..]].concat(), 0);
    let declared = "\n[code.languages.postgres]\ninclude = [\"**/*.sql\"]\n\
                    comment_prefixes = [\"--\", \"*\"]\n";
    assert!(project.read(".mara/config.toml").contains(declared));

    let migration = "db/migrations/001_invoice.sql";
    project.write(migration, MIGRATION);
    let marked = |statement: &str| format!("-- @mara implements REQ-AUDIT\n{statement};\n");
    let owners: String = OWNERS.iter().map(|(sql, _)| marked(sql)).collect();
    project.write("db/owners.sql", owners);
    let commented = |&(sql, name): &(&str, &str)| {
        marked(&sql.replacen(&format!(" {name}"), &format!(" /* a */ /* b */ {name}"), 1))
    };
    project.write(
        "db/commented.sql",
        OWNERS.iter().map(commented).collect::<String>(),
    );
    project.write(
        "db/file.sql",
        FILE.iter().map(|sql| marked(sql)).collect::<String>(),
    );

    // One process, which loads the grammar once.
    let mut mcp = project.mcp();
    let (invoice, total) = (Some("billing.invoice"), Some("billing.total"));
    let login = [
        at(4, invoice, 3),
        at(14, Some("\"Billing\".\"Open Invoice\""), 12),
        at(16, total, 15),
        at(23, total, 22),
        at(25, Some("close_all"), 24),
        at(1, None, 29),
    ];
    assert_eq!(links(&mut mcp, "REQ-LOGIN", migration), login);
    let audit = [
        at(4, invoice, 6),
        at(4, invoice, 9),
        at(25, Some("close_all"), 26),
    ];
    assert_eq!(links(&mut mcp, "REQ-AUDIT", migration), audit);
    let expected: Vec<_> = (1..)
        .step_by(2)
        .zip(OWNERS)
        .map(|(line, (_, name))| at(line + 1, Some(name), line))
        .collect();
    for path in ["db/owners.sql", "db/commented.sql"] {
        assert_eq!(links(&mut mcp, "REQ-AUDIT", path), expected, "{path}");
    }
    let expected: Vec<_> = (1..)
        .step_by(2)
        .zip(FILE)
        .map(|(line, _)| at(1, None, line))
        .collect();
    assert_eq!(links(&mut mcp, "REQ-AUDIT", "db/file.sql"), expected);

    // `get` tells the overloads apart by their lines, from the marker and from inside the body.
    for (line, first, last) in [(15, 16, 21), (19, 16, 21), (22, 23, 23)] {
        let found = mcp.call("get", json!({"node": format!("{migration}:{line}")}));
        let text: Vec<&str> = MIGRATION.lines().collect();
        assert_eq!(found["node"]["line"], first, "{found}");
        assert_eq!(found["node"]["declaration"], "billing.total", "{found}");
        let body = text[first - 1..last].join("\n") + "\n";
        assert_eq!(found["content"], body, "{found}");
    }

    // Without the cached module, the basic level cannot tell quoted text from a comment.
    fs::remove_dir_all(project.home().join(".cache/mara/grammars")).unwrap();
    let mut mcp = project.mcp();
    let result = mcp.call("relation_list", json!({"node": "REQ-LOGIN"}));
    assert_eq!(result["diagnostics"][0]["code"], "unavailable-grammar");
    let basic = [3, 8, 12, 15, 18, 22, 24, 29].map(|line| at(line, None, line));
    assert_eq!(links(&mut mcp, "REQ-LOGIN", migration), basic);
}

/// Lines that hold a marker each, with the name of the test below it, and whether its cases can have
/// another name. Statements without a name are no tests.
const PGTAP: &[(&str, &str, bool)] = &[
    ("SELECT plan(3)", "", false),
    ("SELECT ok(true, 'signs in')", "signs in", false),
    ("select public.is( 1, 1, 'folds' )", "folds", false),
    (
        "SELECT results_eq('SELECT 1', 'VALUES (1)', 'it''s \"one\"' /* why */)",
        "it''s \"one\"",
        false,
    ),
    ("SELECT pass('counts') FROM t", "counts", false),
    (
        "WITH n (a) AS (VALUES (1)) SELECT ok(a > 0, 'positive') FROM n ORDER BY 1",
        "positive",
        false,
    ),
    // Without a description, pgTAP writes one of its own, or none.
    ("SELECT has_table('t')", "has_table('t')", true),
    ("SELECT has_table('t', 'exists')", "exists", false),
    ("SELECT is(a, 'paid')", "is(a, 'paid')", true),
    ("SELECT cmp_ok(a, '<', 'b')", "cmp_ok(a, '<', 'b')", true),
    ("SELECT cmp_ok(a, '<', 'b', 'sorts')", "sorts", false),
    (
        "SELECT fk_ok('a', 'b', 'c', 'd')",
        "fk_ok('a', 'b', 'c', 'd')",
        true,
    ),
    (
        "SELECT fk_ok('a', 'b', 'c', 'd', 'refers')",
        "refers",
        false,
    ),
    (
        "SELECT fk_ok('s', 'a', 'b', 's', 'c', 'd')",
        "fk_ok('s', 'a', 'b', 's', 'c', 'd')",
        true,
    ),
    (
        "SELECT fk_ok('s', 'a', 'b', 's', 'c', 'd', 'refers too')",
        "refers too",
        false,
    ),
    (
        "SELECT trigger_is('s', 't', 'r', 's', 'f')",
        "trigger_is('s', 't', 'r', 's', 'f')",
        true,
    ),
    (
        "SELECT trigger_is('s', 't', 'r', 's', 'f', 'audits')",
        "audits",
        false,
    ),
    // pgTAP extends this one: `one isa integer`.
    (
        "SELECT isa_ok(1, 'int', 'one')",
        "isa_ok(1, 'int', 'one')",
        true,
    ),
    // The second of three arguments is an error code when it has five characters.
    (
        "SELECT throws_ok('q', '22012', 'by zero')",
        "throws_ok('q', '22012', 'by zero')",
        true,
    ),
    (
        "SELECT throws_ok('q', 'by zero', 'divides')",
        "divides",
        false,
    ),
    (
        "SELECT ok(true, format('%s', 1))",
        "ok(true, format('%s', 1))",
        true,
    ),
    ("SELECT ok(true, E'a\\tb')", "ok(true, E'a\\tb')", true),
    ("SELECT ok(true)", "ok(true)", true),
    ("SELECT ok(true, '')", "ok(true, '')", true),
    ("SELECT ok(true, $$quoted$$)", "ok(true, $$quoted$$)", true),
    (
        "SELECT ok(true, 'two\nlines')",
        "ok(true, 'two\nlines')",
        true,
    ),
    ("SELECT pass()", "pass()", true),
    ("SELECT skip('later', 1)", "", false),
    ("SELECT todo('later', 1)", "", false),
    ("SELECT diag('note')", "", false),
    ("SELECT * FROM finish()", "", false),
    ("SELECT * FROM runtests('app'::name)", "", false),
    ("SELECT ok_later(1, 'x')", "", false),
    ("SELECT 'ok(true, ''quoted'')'", "", false),
    // As many arguments with a description and without one, by their types.
    (
        "SELECT function_returns('f', 'int', 'returns')",
        "returns",
        false,
    ),
    (
        "SELECT col_type_is('t', 'c', 'int', 'is a number')",
        "is a number",
        false,
    ),
    (
        "SELECT domain_type_is('d', 'int', 'extends')",
        "extends",
        false,
    ),
    ("SELECT has_index('t', 'i', 'is fast')", "is fast", false),
    // Here pgTAP reports the last argument, also when it looks like an expression.
    (
        "SELECT has_index('s', 't', 'i', 'lower(a)')",
        "lower(a)",
        false,
    ),
    (
        "SELECT col_type_is('s', 't', 'c', 's', 'int'::text, 'has a type')",
        "has a type",
        false,
    ),
    (
        "SELECT function_returns('s', 'f', ARRAY['int'], 'int'::text, 'is a sum')",
        "is a sum",
        false,
    ),
    (
        "SELECT ok(true, '[t] has {braces}')",
        "[t] has {braces}",
        false,
    ),
    // An error code has five bytes.
    (
        "SELECT throws_ok('q', 'café', 'divides')",
        "throws_ok('q', 'café', 'divides')",
        true,
    ),
    (
        "SELECT throws_ok('q', 'a€b', 'divides')",
        "throws_ok('q', 'a€b', 'divides')",
        true,
    ),
    ("SELECT throws_ok('q', 'cafe', 'divides')", "divides", false),
    (
        "SELECT throws_ok('q', 'cafés!', 'divides')",
        "divides",
        false,
    ),
    // pgTAP writes the second line as a comment.
    ("SELECT ok(true, 'one\rtwo')", "ok(true, 'one\rtwo')", true),
    ("SELECT pass(/* none */)", "pass(/* none */)", true),
    (
        "SELECT -- why\n  ok( -- first\n    true, -- second\n    'explains' -- third\n  )",
        "explains",
        false,
    ),
    (
        "SELECT /* a */ /* b */ ok(true, 'aliased') AS t",
        "aliased",
        false,
    ),
    (
        "WITH n AS (SELECT 1) /* a */ SELECT /* b */ ok(true, 'after with')",
        "after with",
        false,
    ),
    ("SELECT ok(true, 'part') || 'x'", "", false),
    ("SELECT ok(true, 'first'), ok(true, 'second')", "", false),
    // The assertion is part of another statement.
    ("PREPARE q AS SELECT ok(true, 'prepared')", "", false),
    ("SELECT * FROM (SELECT ok(true, 'inner')) t", "", false),
];

/// Calls whose last argument is a value, although other calls with as many end with a description. The
/// name is the whole call.
const VALUES: &[&str] = &[
    "function_lang_is('f', ARRAY['int'], 'sql')",
    "function_returns('f', ARRAY['int'], 'int')",
    "volatility_is('f', ARRAY['int'], 'stable')",
    "is_indexed('s', 't'::name, 'c')",
    "has_index('t', 'i', 'lower(c)')",
    "domain_type_is('s'::name, 'd', 'int')",
    "domain_type_isnt('s'::name, 'd', 'int')",
    "is_ancestor_of('s', 'a', 's', 'b')",
    "isnt_ancestor_of('s', 'a', 's', 'b')",
    "is_descendent_of('s', 'a', 's', 'b')",
    "isnt_descendent_of('s', 'a', 's', 'b')",
    "function_lang_is('s', 'f', ARRAY['int'], 'sql')",
    "function_returns('s', 'f', ARRAY['int'], 'int')",
    "volatility_is('s', 'f', ARRAY['int'], 'stable')",
    "function_owner_is('s', 'f', ARRAY['int'], 'alice')",
    "col_type_is('s'::name, 't'::name, 'c'::name, 'int')",
    "policy_cmd_is('s', 't', 'p'::name, 'all')",
    "rule_is_on('s', 't', 'r'::name, 'insert')",
    "col_type_is('s', 't', 'c', 'int'::name, 'text')",
    // An array in a string.
    "tables_are('s'::name, '{t}')",
    "columns_are('s', 't'::name, ' {c}')",
    "table_privs_are('s', 't', 'alice'::name, '[1:1]={SELECT}')",
];

/// Functions with a marker each, and the name of the test that `runtests()` makes of it.
const XUNIT: &[(&str, bool)] = &[
    ("app.test_total()", true),
    ("app.\"test Quoted\"()", true),
    ("app.test_comment(/* none */)", true),
    ("app.setup_total()", false),
    ("app.latest()", false),
    // `runtests()` calls it without its argument and fails.
    ("app.test_helper(a int)", false),
];

// @mara verifies REQ-TEST-DECLARATIONS
// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn pgtap_assertions_and_test_functions_are_tests_that_own_their_markers() {
    let mut project = Project::new();
    let program = ".include \"mara.dl\"\n\
                   .decl found(path: Path, line: number, last: number, name: symbol, own: symbol)\n\
                   found(p, l, z, n, d) :- test_declaration(p, l, z, \"\", n, d).\n";
    project.write(".mara/rules/tests.dl", program);
    let config = project.read(".mara/config.toml")
        + "\n[queries.found]\nprogram = \".mara/rules/tests.dl\"\nrelation = \"found\"\n\
           description = \"Tests\"\n\n[code.languages.postgres]\ninclude = [\"**/*.sql\"]\n\
           comment_prefixes = [\"--\", \"*\"]\n";
    project.write(".mara/config.toml", config);
    project.install_grammar("postgres");
    project.install_tests("postgres");

    let mut source = String::new();
    let mut line = 1;
    // The rows of `found`, and the links of the markers.
    let (mut tests, mut owners) = (Vec::new(), Vec::new());
    let mut add = |sql: &str, name: Option<&str>, test: Option<bool>| {
        source += &format!("-- @mara verifies REQ-AUDIT\n{sql};\n");
        let last = line + sql.lines().count() as u64;
        if let Some(derived) = test {
            let own = if derived { "derived" } else { "own" };
            tests.push(json!(["tests/a.sql", line + 1, last, name.unwrap(), own]));
        }
        owners.push(at(if name.is_some() { line + 1 } else { 1 }, name, line));
        line = last + 1;
    };
    for (sql, name, derived) in PGTAP {
        let name = Some(*name).filter(|name| !name.is_empty());
        add(sql, name, name.map(|_| *derived));
    }
    for call in VALUES {
        add(&format!("SELECT {call}"), Some(call), Some(true));
    }
    for (function, test) in XUNIT {
        let sql = format!(
            "CREATE FUNCTION {function} RETURNS SETOF text LANGUAGE sql AS $$\n\
             SELECT ok(true, 'inside')\n$$"
        );
        let name = &function[..function.find('(').unwrap()];
        add(&sql, Some(name), test.then_some(false));
    }
    // The grammar reads this body, and its assertion is still a part of the function.
    let atomic = "CREATE FUNCTION app.setup_atomic() RETURNS text LANGUAGE sql BEGIN ATOMIC\n\
                  SELECT ok(true, 'in setup');\nEND";
    add(atomic, Some("app.setup_atomic"), None);
    project.write("tests/a.sql", source);

    let mut mcp = project.mcp();
    let result = mcp.call("query_execute", json!({"name": "found", "limit": 100}));
    let mut found: Vec<Value> = (result["rows"].as_array().unwrap().iter())
        .map(|row| row["values"].clone())
        .collect();
    found.sort_by_key(|row| row[1].as_u64());
    assert_eq!(found, tests);
    assert_eq!(links(&mut mcp, "REQ-AUDIT", "tests/a.sql"), owners);
}
