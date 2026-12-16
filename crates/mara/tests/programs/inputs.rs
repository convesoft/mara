//! Request inputs through the CLI: a gate lists the inputs `candidate` (one symbol) and `result`
//! (two symbols and a number), supplied with `--input` and `--complete`. A query on the same
//! program shows what it read. The MCP rows are in the `mcp` test's parity case.

use serde_json::{Value, json};

use crate::{Run, Sandbox, mid};

const PROGRAM: &str = r#".include "mara.dl"
.decl candidate(c: symbol)
.decl result(m: Mid, outcome: symbol, run: number)
.decl read_result(m: Mid, outcome: symbol, run: number, c: symbol)
read_result(m, o, r, c) :- result(m, o, r), candidate(c).
.decl subject(m: Mid)
subject(m) :- item(m, "requirement", _, _, _, _).
.decl has(m: Mid)
has(m) :- result(m, _, _).
.decl failed(m: Mid, why: symbol)
failed(m, "fail") :- subject(m), result(m, "fail", _).
failed(m, "missing") :- subject(m), !has(m), source_complete("result").
.decl missing(m: Mid)
missing(m) :- subject(m), !has(m), !source_complete("result").
"#;

const ENTRIES: &str = r#"
[gates.verified]
program = ".mara/rules/gate.dl"
description = "Named requirements pass"
subjects = ["subject"]
conditions = ["failed"]
unavailable = ["missing"]
inputs = ["candidate", "result"]

[queries.read]
program = ".mara/rules/gate.dl"
relation = "read_result"
description = "The results as read, with the candidate"
inputs = ["candidate", "result"]
"#;

/// `REQ-A` fails, `NEED-ONE` (no subject) passes at the limits of a number column, `REQ-B` has
/// no result.
fn results() -> Value {
    json!([
        [mid(1), "fail", -2147483648_i64],
        [mid(3), "pass", 2147483647],
    ])
}

fn sandbox() -> Sandbox {
    let sandbox = Sandbox::new();
    sandbox.program("gate.dl", PROGRAM, ENTRIES);
    sandbox.write("results.json", &results().to_string());
    sandbox
}

const SUPPLIED: [&str; 4] = [
    "--input",
    "candidate=abc",
    "--input",
    "result=@results.json",
];

fn gate(sandbox: &Sandbox, extra: &[&str]) -> Run {
    let mut args = vec![
        "query", "gate", "verified", "--id", "REQ-A", "--id", "REQ-B",
    ];
    args.extend(extra);
    let run = sandbox.mara(&args);
    assert_eq!(run.spawns(), run.runs(), "Mara starts no other process");
    run
}

fn outcomes(run: &Run) -> Vec<(String, String)> {
    let items = run.json["items"]
        .as_array()
        .unwrap_or_else(|| panic!("{run:#?}"));
    (items.iter())
        .map(|item| {
            let id = item["item"]["id"].as_str().unwrap().to_owned();
            (id, item["outcome"].as_str().unwrap().to_owned())
        })
        .collect()
}

// @mara verifies REQ-EXTERNAL-RECORDS-AS-SUPPLIED
#[test]
fn the_program_reads_exactly_the_supplied_rows() {
    let sandbox = sandbox();
    let mut args = vec!["query", "execute", "read"];
    args.extend(SUPPLIED);
    let run = sandbox.mara(&args);
    assert_eq!(run.status, 0, "{run:#?}");
    let rows: Vec<&Value> = (run.json["rows"].as_array().unwrap().iter())
        .map(|row| &row["values"])
        .collect();
    assert_eq!(
        rows,
        [
            &json!([mid(1), "fail", -2147483648_i64, "abc"]),
            &json!([mid(3), "pass", 2147483647, "abc"]),
        ],
        "read as given"
    );
    assert_eq!((run.runs(), run.spawns()), (1, 1));
}

// @mara verifies REQ-EXTERNAL-RECORDS-AS-SUPPLIED
#[test]
fn a_fail_row_fails_its_item_and_a_missing_result_is_unavailable_until_complete() {
    let sandbox = sandbox();
    let run = gate(&sandbox, &SUPPLIED);
    assert_eq!(run.status, 1, "{run:#?}");
    let expected = |b: &str| {
        vec![
            ("REQ-A".into(), "failed".into()),
            ("REQ-B".into(), b.into()),
        ]
    };
    assert_eq!(outcomes(&run), expected("unavailable"));
    assert_eq!(
        run.json["items"][0]["rows"],
        json!([{"relation": "failed", "role": "condition", "values": [mid(1), "fail"]}])
    );
    let mut complete = SUPPLIED.to_vec();
    complete.extend(["--complete", "result"]);
    let run = gate(&sandbox, &complete);
    assert_eq!(outcomes(&run), expected("failed"));
    assert_eq!(
        run.json["items"][1]["rows"],
        json!([{"relation": "failed", "role": "condition", "values": [mid(2), "missing"]}])
    );
    assert_eq!((run.runs(), run.spawns()), (1, 1));
}

/// Refused, naming the input, row or column, before any run.
#[track_caller]
fn refused(sandbox: &Sandbox, extra: &[&str], code: &str, named: &[&str]) {
    let run = gate(sandbox, extra);
    assert_eq!(run.status, 1, "{extra:?}: {run:#?}");
    assert_eq!(run.json["error"]["code"], code, "{extra:?}: {run:#?}");
    let message = run.json["error"]["message"].as_str().unwrap();
    for part in named {
        assert!(message.contains(part), "{extra:?}: {message}");
    }
    assert_eq!((run.runs(), run.spawns()), (0, 0), "{extra:?}");
}

#[test]
fn an_omitted_unlisted_or_repeated_input_is_refused_before_any_run() {
    let sandbox = sandbox();
    refused(
        &sandbox,
        &["--input", "candidate=abc"],
        "missing-input",
        &["`result`"],
    );
    let malformed = gate(&sandbox, &["--input", "candidate"]);
    assert_eq!(malformed.status, 2, "{malformed:#?}");
    assert_eq!(malformed.json["error"]["code"], "invalid-argument");
    assert_eq!(malformed.runs(), 0);
    let mut extra = SUPPLIED.to_vec();
    extra.extend(["--input", "other=1"]);
    refused(&sandbox, &extra, "unlisted-input", &["`other`"]);
    let mut extra = SUPPLIED.to_vec();
    extra.extend(["--complete", "other"]);
    refused(&sandbox, &extra, "unlisted-input", &["`other`"]);
    let mut extra = SUPPLIED.to_vec();
    extra.extend(["--input", "candidate=def"]);
    refused(&sandbox, &extra, "repeated-input", &["`candidate`"]);
}

#[test]
fn a_wrong_row_is_refused_naming_its_row_and_column() {
    let sandbox = sandbox();
    let a = mid(1);
    let cases = [
        (json!([[a, "fail"]]), "row 1: 2 columns"),
        (
            json!([[a, "fail", 1], [a, "fail", 1, 2]]),
            "row 2: 4 columns",
        ),
        (json!([[a, "fail", null]]), "row 1, column 3"),
        (json!([[1, "fail", 1]]), "row 1, column 1"),
        (json!([[a, "fail", "1"]]), "row 1, column 3"),
        (json!([[a, "fail", 1.5]]), "row 1, column 3"),
        (json!([[a, "fail", 2147483648_i64]]), "row 1, column 3"),
        (json!([[a, "fail", -2147483649_i64]]), "row 1, column 3"),
        (json!({"rows": []}), "not a JSON list of rows"),
        (json!([[a, "fail", 1], "x"]), "row 2"),
    ];
    for (rows, expected) in cases {
        sandbox.write("wrong.json", &rows.to_string());
        let extra = ["--input", "candidate=abc", "--input", "result=@wrong.json"];
        refused(&sandbox, &extra, "invalid-input", &["`result`", expected]);
    }
    sandbox.write("broken.json", "[[\"a\", ");
    let extra = ["--input", "candidate=abc", "--input", "result=@broken.json"];
    refused(&sandbox, &extra, "invalid-input", &["is not JSON"]);
    let extra = [
        "--input",
        "candidate=abc",
        "--input",
        "result=@missing.json",
    ];
    refused(&sandbox, &extra, "invalid-input", &["cannot be read"]);
}

/// Nothing supplied is stored: a later request without the inputs is refused as omitting them,
/// and the project tree is as it was.
#[test]
fn a_later_request_without_inputs_is_refused_with_the_project_tree_unchanged() {
    let sandbox = sandbox();
    let before = sandbox.files();
    let tmp = sandbox.tmp_entries();
    let mut complete = SUPPLIED.to_vec();
    complete.extend(["--complete", "result"]);
    assert_eq!(gate(&sandbox, &complete).runs(), 1);
    refused(&sandbox, &[], "missing-input", &["`candidate`"]);
    refused(
        &sandbox,
        &["--input", "candidate=abc"],
        "missing-input",
        &["`result`"],
    );
    assert!(sandbox.files() == before, "a file changed");
    assert_eq!(sandbox.tmp_entries(), tmp);
}

const RECORDS: &str = r#".include "mara.dl"
.decl code_record(x: symbol)
.decl subject(m: Mid)
subject(m) :- item(m, _, _, _, _, _).
.decl missing(m: Mid)
missing(m) :- subject(m), !code_link(_, m, _, _, _, _), !code_record("required"),
              source_complete("code"), source_complete("code_record").
.decl unknown(m: Mid)
unknown(m) :- subject(m), !source_complete("code").
unknown(m) :- subject(m), !source_complete("code_record").
"#;

const RECORD_ENTRIES: &str = r#"
[code]
format_version = 1

[code.languages.rust]
include = ["src/**/*.rs"]
comment_prefixes = ["//"]

[queries.subjects]
program = ".mara/rules/gate.dl"
description = "All subjects"
relation = "subject"

[queries.absent]
program = ".mara/rules/gate.dl"
description = "Missing records"
relation = "missing"
inputs = ["code_record"]

[views.absent-table]
program = ".mara/rules/gate.dl"
description = "Missing records as a table"
relation = "missing"
inputs = ["code_record"]

[gates.verified]
program = ".mara/rules/gate.dl"
description = "Check both sources"
subjects = ["subject"]
conditions = ["missing"]
unavailable = ["unknown"]
inputs = ["code_record"]
"#;

fn unreadable_code(sandbox: &Sandbox) {
    use std::os::unix::fs::PermissionsExt;

    sandbox.write("src/demo.rs", "fn demo() {}");
    let path = sandbox.project().join("src/demo.rs");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000)).unwrap();
}

// @mara verifies ADR-RESERVE-CODE-SOURCE
// @mara verifies REQ-EXTERNAL-RECORDS-AS-SUPPLIED
// @mara verifies REQ-UNAVAILABLE-NOT-PARTIAL
#[test]
fn neither_a_complete_scan_nor_a_complete_input_can_certify_the_other() {
    let sandbox = Sandbox::new();
    let entries = RECORD_ENTRIES.replace("code_record", "code");
    sandbox.program("gate.dl", &RECORDS.replace("code_record", "code"), &entries);
    let lines: Vec<u64> = crate::config(&entries)
        .lines()
        .enumerate()
        .filter(|(_, line)| line.starts_with("inputs ="))
        .map(|(i, _)| i as u64 + 1)
        .collect();
    let check = |diagnostics: &[Value], line| {
        crate::assert_diagnostic(
            diagnostics,
            "invalid-relation",
            ".mara/config.toml",
            line,
            &[
                "`code`",
                "Rename the input",
                "external relation",
                "request key",
                "code_record",
            ],
        );
    };
    let validation = sandbox.validate();
    assert_eq!(validation.status, 1, "{validation:#?}");
    assert_eq!(
        validation.diagnostics().len(),
        lines.len(),
        "{validation:#?}"
    );
    for &line in &lines {
        check(validation.diagnostics(), line);
    }
    let subjects = sandbox.mara(&["query", "execute", "subjects"]);
    assert_eq!(subjects.status, 0, "{subjects:#?}");
    assert_eq!(subjects.json["rows"].as_array().unwrap().len(), 3);

    // An empty scan used to certify partial records. A complete request used to
    // certify an unreadable file. Both requests must stop before evaluation.
    for complete in [false, true] {
        if complete {
            unreadable_code(&sandbox);
        }
        for (command, name, line) in [
            ("execute", "absent", lines[0]),
            ("view", "absent-table", lines[1]),
            ("gate", "verified", lines[2]),
            ("report", "verified", lines[2]),
        ] {
            let mut args = vec![
                "query",
                command,
                name,
                "--id",
                "REQ-A",
                "--input",
                "code=partial",
            ];
            if complete {
                args.extend(["--complete", "code"]);
            }
            let run = sandbox.mara(&args);
            assert_eq!(run.status, 1, "{run:#?}");
            assert_eq!((run.runs(), run.spawns()), (0, 0), "{args:?}");
            let json = &run.json;
            if matches!(command, "execute" | "view") {
                assert_eq!(json["error"]["code"], "program-failed");
                assert!(json.get("rows").is_none());
                check(json["error"]["diagnostics"].as_array().unwrap(), line);
            } else {
                assert_eq!(json[command]["outcome"], "unavailable");
                if command == "gate" {
                    assert_eq!(json["items"][0]["outcome"], "unavailable");
                    assert_eq!(json["items"][0]["rows"], json!([]));
                } else {
                    assert_eq!(json["rows"], json!([]));
                }
                check(run.diagnostics(), line);
            }
        }
    }
}

// @mara verifies REQ-CODE-MARKER-LINKS
// @mara verifies REQ-EXTERNAL-RECORDS-AS-SUPPLIED
#[test]
fn a_missing_record_requires_both_the_scan_and_the_renamed_input_to_be_complete() {
    let sandbox = Sandbox::new();
    sandbox.program("gate.dl", RECORDS, RECORD_ENTRIES);
    assert_eq!(sandbox.validate().status, 0);
    let partial = ["--input", "code_record=partial"];
    let complete = [partial, ["--complete", "code_record"]].concat();
    assert_eq!(
        gate(&sandbox, &partial).json["gate"]["outcome"],
        "unavailable"
    );
    assert_eq!(gate(&sandbox, &complete).json["gate"]["outcome"], "failed");
    unreadable_code(&sandbox);
    let run = gate(&sandbox, &complete);
    assert_eq!(run.json["gate"]["outcome"], "unavailable", "{run:#?}");
    assert_eq!(run.with_code("io-error")[0]["path"], "src/demo.rs");
    assert_eq!((run.runs(), run.spawns()), (1, 1));
}
