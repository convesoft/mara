//! Check fact rows and input validation. The integration tests in `crates/mara/tests/facts` pass
//! them through Soufflé.

use std::sync::Arc;

use serde_json::json;

use super::*;
use crate::document::DocumentKey;
use crate::hash::Hash;
use crate::schema::parse_schema;
use crate::snapshot::{DocumentInput, ParsedFile, SnapshotInputs};
use crate::work::WorkCounts;

const A: &str = "01M7D8DZ2663WP3A037SR2HJH2";
const B: &str = "01M7D8DZ2RBHGQBYAV7V3789H7";

const SCHEMA: &str = "format_version = 1\nstatuses = [\"draft\", \"in_review\"]\n\n\
    [types.requirement]\nid_prefix = \"REQ-\"\ndescription = \"R.\"\n\n\
    [types.requirement.fields.priority]\nkind = \"enum\"\nvalues = [\"very_high\", \"low\"]\n\n\
    [types.requirement.fields.owner]\nkind = \"text\"\nrepeatable = true\n\n\
    [relations.satisfies]\ninverse = \"satisfied_by\"\ndescription = \"S.\"\n\
    targets = { requirement = [\"requirement\"] }\n";

fn snapshot(text: &str) -> Snapshot {
    let (schema, diagnostics) = parse_schema(".mara/schema.toml", SCHEMA.as_bytes());
    assert_eq!(diagnostics, []);
    let mut work = WorkCounts::default();
    let input = DocumentInput {
        path: "docs/a.mara.md".into(),
        key: DocumentKey::new(Hash::of_file(text.as_bytes(), &mut work)),
        file: Arc::new(ParsedFile::parse(text.as_bytes().to_vec(), &mut work)),
    };
    SnapshotInputs::new(vec![input], schema.map(Arc::new), None, None).build(&mut work)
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
         Mentions [B](#{B}).\n\n---\n\n<a id=\"{B}\"></a>\n\n### Beta\n\n\
         | Type | Requirement |\n| --- | --- |\n"
    );
    let snapshot = snapshot(&text);
    let facts = snapshot.facts();
    let path = s("docs/a.mara.md");
    assert_eq!(
        rows(facts, "item"),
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
        ]
    );
    assert_eq!(
        rows(facts, "title"),
        [vec![s(A), s("Alpha")], vec![s(B), s("Beta")]]
    );
    assert_eq!(
        rows(facts, "revision"),
        [
            vec![s(A), s(&snapshot.revision(0))],
            vec![s(B), s(&snapshot.revision(1))]
        ]
    );
    assert_eq!(
        rows(facts, "content_revision"),
        [
            vec![s(A), s(&snapshot.content_revision(0))],
            vec![s(B), s(&snapshot.content_revision(1))]
        ]
    );
    assert_eq!(
        rows(facts, "field"),
        [
            vec![s(A), s("priority"), s("very_high")],
            vec![s(A), s("owner"), s("Ann")],
            vec![s(A), s("owner"), s("Bob")],
        ]
    );
    let line = Value::Number(13);
    assert_eq!(
        rows(facts, "edge"),
        [vec![s("satisfies"), s(A), s(B), path, line]],
        "a mention is no edge"
    );
    assert_eq!(rows(facts, "folded")[0], vec![s("Alpha"), s("alpha")]);
    assert_eq!(rows(facts, "folded").len(), 5, "each text once");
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
