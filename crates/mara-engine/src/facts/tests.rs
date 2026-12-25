//! Check fact rows and input validation. The integration tests in `crates/mara/tests/facts` pass
//! them through Soufflé.

use serde_json::json;

use super::*;
use crate::snapshot::tests;
use crate::validation::resolve;

const A: &str = "01M7D8DZ2663WP3A037SR2HJH2";
const B: &str = "01M7D8DZ2RBHGQBYAV7V3789H7";
const C: &str = "01M7D8DZ39AMW9NPW9NA17D4S4";

const SCHEMA: &str = "format_version = 1\nstatuses = [\"draft\", \"in_review\"]\n\n\
    [types.requirement]\nid_prefix = \"REQ-\"\ndescription = \"R.\"\n\n\
    [types.requirement.fields.priority]\nkind = \"enum\"\nvalues = [\"very_high\", \"low\"]\n\n\
    [types.requirement.fields.owner]\nkind = \"text\"\nrepeatable = true\n\n\
    [relations.satisfies]\ninverse = \"satisfied_by\"\ndescription = \"S.\"\n\
    targets = { requirement = [\"requirement\"] }\n";

fn snapshot(text: &str) -> Snapshot {
    let documents = [("docs/a.mara.md", text.to_owned())];
    tests::snapshot(&documents, Some(tests::schema(SCHEMA)))
}

fn s(text: &str) -> Value {
    Value::Symbol(text.into())
}

fn rows<'f>(facts: &'f Facts, name: &str) -> &'f [Vec<Value>] {
    let relation = facts.relations.iter().find(|r| r.name == name).unwrap();
    &relation.rows
}

// @mara verifies ADR-GENERIC-FACT-BRIDGE
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn derives_each_relation_with_schema_names() {
    let text = format!(
        "<a id=\"{A}\"></a>\n\n### Alpha\n\n| Type | Requirement |\n| --- | --- |\n\
         | ID | REQ-A |\n| Status | In Review |\n| Priority | Very High |\n| Owner | Ann |\n\
         | Owner | Bob |\n| Unknown | x |\n| Satisfies | [B](#{B}) |\n\n\
         Mentions [B](a.mara.md#{B}).\n\n---\n\n<a id=\"{B}\"></a>\n\n### Beta\n\n\
         | Type | Requirement |\n| --- | --- |\n\n---\n\n<a id=\"{C}\"></a>\n\n\
         ### Gamma\n\n| Type | Requirement |\n| --- | --- |\n| Owner | Ann |\n"
    );
    let snapshot = snapshot(&text);
    let facts = snapshot.facts();
    // No contract gives the order of the rows.
    let sorted = |name: &str| {
        let mut rows = rows(facts, name).to_vec();
        rows.sort();
        rows
    };
    let path = s("docs/a.mara.md");
    assert_eq!(
        sorted("item"),
        [
            vec![
                s(A),
                s("requirement"),
                s("REQ-A"),
                s("in_review"),
                path.clone(),
                Value::Number(1)
            ],
            vec![
                s(B),
                s("requirement"),
                s(""),
                s(""),
                path.clone(),
                Value::Number(19)
            ],
            vec![
                s(C),
                s("requirement"),
                s(""),
                s(""),
                path.clone(),
                Value::Number(28)
            ],
        ]
    );
    assert_eq!(
        sorted("title"),
        [
            vec![s(A), s("Alpha")],
            vec![s(B), s("Beta")],
            vec![s(C), s("Gamma")]
        ]
    );
    assert_eq!(
        sorted("revision"),
        [
            vec![s(A), s(&snapshot.revision(0))],
            vec![s(B), s(&snapshot.revision(1))],
            vec![s(C), s(&snapshot.revision(2))]
        ]
    );
    assert_eq!(
        sorted("content_revision"),
        [
            vec![s(A), s(&snapshot.content_revision(0))],
            vec![s(B), s(&snapshot.content_revision(1))],
            vec![s(C), s(&snapshot.content_revision(2))]
        ]
    );
    assert_ne!(
        sorted("content_revision")[0],
        sorted("revision")[0],
        "the path of a link to a MID counts only for the revision"
    );
    assert_eq!(
        sorted("field"),
        [
            vec![s(A), s("owner"), s("Ann")],
            vec![s(A), s("owner"), s("Bob")],
            vec![s(A), s("priority"), s("very_high")],
            vec![s(C), s("owner"), s("Ann")],
        ]
    );
    let line = Value::Number(13);
    assert_eq!(
        sorted("edge"),
        [vec![s("satisfies"), s(A), s(B), path, line]],
        "a mention is no edge"
    );
    assert_eq!(
        sorted("folded"),
        [
            ["Alpha", "alpha"],
            ["Ann", "ann"],
            ["Beta", "beta"],
            ["Bob", "bob"],
            ["Gamma", "gamma"],
            ["very_high", "very_high"],
        ]
        .map(|row| row.map(s).to_vec()),
        "each text once"
    );
    assert!(
        std::ptr::eq(snapshot.facts(), facts),
        "derived once per snapshot"
    );
    assert!(facts.relations.iter().all(|r| r.json.get().is_none()));
    let first = &facts.relations[0];
    let unrendered = first.clone();
    let item = first.json();
    assert_eq!(first, &unrendered);
    assert!(std::ptr::eq(item, snapshot.facts().relations[0].json()));
    assert!(facts.relations[1..].iter().all(|r| r.json.get().is_none()));
    assert!(item.starts_with(&format!("[[\"{A}\",\"requirement\",\"REQ-A\",")));
}

#[test]
fn writes_symbols_escaped_and_numbers_as_numbers() {
    let relation = Relation::new(
        "r",
        vec![
            vec![s("a\tb\n\"\\é"), Value::Number(i32::MIN)],
            vec![s(""), Value::Number(7)],
        ],
    );
    assert_eq!(relation.json(), r#"[["a\tb\n\"\\é",-2147483648],["",7]]"#);
}

fn listed() -> Vec<InputDecl> {
    vec![
        InputDecl {
            name: "candidate".into(),
            columns: vec![Column::Symbol],
        },
        InputDecl {
            name: "result".into(),
            columns: vec![Column::Symbol, Column::Symbol, Column::Number],
        },
    ]
}

fn check(result: serde_json::Value) -> Result<Inputs, InputError> {
    let supplied = vec![
        ("candidate".to_owned(), Supplied::Inline("abc".into())),
        ("result".to_owned(), Supplied::Rows(result)),
    ];
    check_inputs(&listed(), supplied, &[])
}

#[test]
fn keeps_supplied_rows_as_given() {
    let inputs = check(json!([
        ["a", "pass", -2147483648],
        ["b", "fail\n\t", 2147483647]
    ]))
    .unwrap();
    assert_eq!(inputs.relations[0].rows, [vec![s("abc")]]);
    assert_eq!(
        inputs.relations[1].rows,
        [
            vec![s("a"), s("pass"), Value::Number(i32::MIN)],
            vec![s("b"), s("fail\n\t"), Value::Number(i32::MAX)],
        ]
    );
    assert_eq!(inputs.source_complete.rows, Vec::<Vec<Value>>::new());
    assert_eq!(inputs.source_complete.json(), "[]");
}

#[test]
fn reads_an_inline_value_as_one_row_of_one_column() {
    let number = InputDecl {
        name: "n".into(),
        columns: vec![Column::Number],
    };
    let inline = |text: &str| vec![("n".to_owned(), Supplied::Inline(text.into()))];
    let inputs = check_inputs(std::slice::from_ref(&number), inline("-2147483648"), &[]).unwrap();
    assert_eq!(inputs.relations[0].rows, [vec![Value::Number(i32::MIN)]]);
    for text in ["2147483648", "1.5", "+1", "x"] {
        let error = check_inputs(std::slice::from_ref(&number), inline(text), &[]).unwrap_err();
        assert!(error.to_string().contains("row 1, column 1"), "{error}");
    }
    let error = check_inputs(
        &listed()[1..],
        vec![("result".into(), Supplied::Inline("a".into()))],
        &[],
    );
    assert!(
        error
            .unwrap_err()
            .to_string()
            .contains("1 column where `result` has 3")
    );
}

// @mara verifies REQ-EXTERNAL-RECORDS-AS-SUPPLIED
#[test]
fn reads_a_flat_list_as_the_rows_of_one_column() {
    let check = |column, rows: serde_json::Value| {
        let input = InputDecl {
            name: "n".into(),
            columns: vec![column],
        };
        check_inputs(&[input], vec![("n".into(), Supplied::Rows(rows))], &[])
            .map(|mut inputs| inputs.relations.remove(0).rows)
    };
    for (column, flat, nested) in [
        (
            Column::Symbol,
            json!(["a", "", "a"]),
            json!([["a"], [""], ["a"]]),
        ),
        (
            Column::Number,
            json!([-2147483648, 2147483647]),
            json!([[-2147483648], [2147483647]]),
        ),
    ] {
        let count = flat.as_array().unwrap().len();
        let rows = check(column, flat).unwrap();
        assert_eq!(rows.len(), count);
        assert_eq!(Ok(rows), check(column, nested));
    }
    assert_eq!(check(Column::Symbol, json!([])), Ok(Vec::new()));
    for (column, rows, expected) in [
        (
            Column::Symbol,
            json!(["a", 42]),
            "row 2, column 1: the number `42`",
        ),
        (
            Column::Symbol,
            json!([["a"], [42]]),
            "row 2, column 1: the number `42`",
        ),
        (Column::Symbol, json!([null]), "row 1, column 1: null"),
        (
            Column::Symbol,
            json!(["a", ["b"]]),
            "row 2, column 1: a list",
        ),
        (Column::Symbol, json!([["a"], "b"]), "row 2: a string"),
        (Column::Symbol, json!([["a", "b"]]), "row 1: 2 columns"),
        (Column::Symbol, json!([[]]), "row 1: 0 columns"),
        (Column::Number, json!([1, "2"]), "row 2, column 1: a string"),
        (Column::Number, json!([1.5]), "row 1, column 1: `1.5`"),
        (
            Column::Number,
            json!([2147483648_i64]),
            "row 1, column 1: `2147483648`",
        ),
    ] {
        let error = check(column, rows.clone()).unwrap_err().to_string();
        assert!(error.contains(expected), "{rows}: {error}");
    }
}

#[test]
fn refuses_a_flat_list_for_several_columns_even_of_their_number() {
    for rows in [json!(["a", "pass", 1]), json!(["a"])] {
        let error = check(rows).unwrap_err().to_string();
        assert!(
            error.contains("row 1: a string where a row is a list"),
            "{error}"
        );
    }
}

#[test]
fn marks_each_complete_input_once() {
    let complete = ["result".to_owned(), "result".to_owned()];
    let supplied = vec![
        ("candidate".to_owned(), Supplied::Inline("abc".into())),
        ("result".to_owned(), Supplied::Rows(json!([]))),
    ];
    let inputs = check_inputs(&listed(), supplied, &complete).unwrap();
    assert_eq!(inputs.source_complete.rows, [vec![s("result")]]);
    assert_eq!(inputs.source_complete.name, "source_complete");
}

/// The directory `docs/x` of the linking file, and each path with what it names: read literally,
/// as a link and as the file of a module. Only a link has escapes and an empty path, and a path
/// that is absolute names nothing for either.
#[test]
fn relative_paths_never_leave_the_project() {
    let same = |path, target| (path, target, target, target);
    let cases = [
        ("", Some("docs/x"), Some("docs/x/a"), Some("docs/x")),
        same(".", Some("docs/x")),
        same("..", Some("docs")),
        same("../..", Some("")),
        same("../../..", None),
        same("../../../docs/x/b", None),
        same("a/..", Some("docs/x")),
        same("a/../..", Some("docs")),
        same("a/../../../..", None),
        ("/b", Some("docs/x/b"), None, None),
        ("//b", Some("docs/x/b"), None, None),
        ("/../../../b", None, None, None),
        same("b/", Some("docs/x/b")),
        same("../", Some("docs")),
        same("b//c", Some("docs/x/b/c")),
        same("..//..//..", None),
        (
            "%2e%2e/b",
            Some("docs/x/%2e%2e/b"),
            Some("docs/b"),
            Some("docs/x/%2e%2e/b"),
        ),
        (
            "%2e%2e/%2E./../b",
            Some("docs/x/%2e%2e/b"),
            None,
            Some("docs/x/%2e%2e/b"),
        ),
        (
            "..%2f..%2f../b",
            Some("docs/x/..%2f..%2f../b"),
            None,
            Some("docs/x/..%2f..%2f../b"),
        ),
        (
            "%2fb",
            Some("docs/x/%2fb"),
            Some("docs/x/b"),
            Some("docs/x/%2fb"),
        ),
        same("..\\..\\b", Some("docs/x/..\\..\\b")),
        same("...", Some("docs/x/...")),
        same("..b/.c/d..", Some("docs/x/..b/.c/d..")),
        same(".. /b", Some("docs/x/.. /b")),
    ];
    for (path, literal, link, module) in cases {
        let from = "docs/x/a";
        assert_eq!(resolve_below_root(from, path).as_deref(), literal, "{path}");
        assert_eq!(resolve(from, path).as_deref(), link, "link {path}");
        assert_eq!(beside(from, path).as_deref(), module, "module {path}");
    }
}
