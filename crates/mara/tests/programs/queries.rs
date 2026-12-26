//! The query, view, gate and `query list` cases of program consumers.

use serde_json::{Value, json};

use crate::{Run, Sandbox, invariant, item, mid};

/// A query and a view on the same relation, an invariant, and a gate.
const PROGRAM: &str = r#".include "mara.dl"
.decl accepted(m: Mid, id: Id)
accepted(m, i) :- item(m, _, i, "accepted", _, _).
.decl retired(m: Mid)
retired(m) :- item(m, _, _, "retired", _, _).
.decl not_listed(m: Mid)
not_listed(m) :- accepted(m, _).
.decl candidate(c: symbol)
.decl subject(m: symbol)
subject(m) :- accepted(m, _), candidate(_).
.decl condition(m: symbol)
condition(m) :- retired(m).
"#;

fn entries() -> String {
    let entry = |table: &str, name: &str, keys: &str| {
        format!("\n[{table}.{name}]\nprogram = \".mara/rules/p.dl\"\n{keys}\n")
    };
    entry(
        "queries",
        "accepted",
        "relation = \"accepted\"\ndescription = \"Accepted items\"",
    ) + &entry(
        "views",
        "accepted-table",
        "relation = \"accepted\"\ndescription = \"Accepted items as a table\"",
    ) + &invariant("retired-items", "p.dl", "retired", "error")
        + &entry(
            "gates",
            "release",
            "description = \"Named items are accepted\"\nsubjects = [\"subject\"]\n\
             conditions = [\"condition\"]\ninputs = [\"candidate\"]",
        )
}

fn sandbox() -> Sandbox {
    let sandbox = Sandbox::new();
    sandbox.program("p.dl", PROGRAM, &entries());
    sandbox
}

/// The values of each row of a `query execute` or `query view` result.
fn values(run: &Run) -> Vec<Value> {
    assert_eq!(run.status, 0, "{run:#?}");
    let rows = run.json["rows"].as_array().unwrap().iter();
    rows.map(|row| row["values"].clone()).collect()
}

#[test]
fn query_list_shows_every_entry_and_nothing_else() {
    let sandbox = sandbox();
    let run = sandbox.mara(&["query", "list"]);
    assert_eq!(run.status, 0, "{run:#?}");
    assert_eq!(
        run.json["entries"],
        json!([
            {"name": "accepted", "kind": "query", "description": "Accepted items", "inputs": []},
            {"name": "accepted-table", "kind": "view", "description": "Accepted items as a table",
             "inputs": []},
            {"name": "retired-items", "kind": "invariant", "description": "retired-items failed",
             "inputs": []},
            {"name": "release", "kind": "gate", "description": "Named items are accepted",
             "inputs": ["candidate"]},
        ])
    );
    assert_eq!((run.runs(), run.spawns()), (0, 0));
    assert_eq!(run.stats["parses"], 0, "no document is read");
}

// @mara verifies REQ-PROJECT-AUTHORED-LOGIC
#[test]
fn a_query_and_a_view_of_the_same_relation_give_the_same_rows() {
    let sandbox = sandbox();
    let query = sandbox.mara(&["query", "execute", "accepted"]);
    let view = sandbox.mara(&["query", "view", "accepted-table"]);
    let rows = values(&query);
    assert_eq!(
        rows,
        [json!([mid(1), "REQ-A"]), json!([mid(3), "NEED-ONE"])],
        "{query:#?}"
    );
    assert_eq!(values(&view), rows);
    assert_eq!(query.json["query"]["relation"], "accepted");
    assert_eq!(
        query.json["query"]["columns"],
        json!([{"name": "m", "type": "symbol"}, {"name": "id", "type": "symbol"}])
    );
    assert_eq!(query.json["rows"][0]["item"]["id"], "REQ-A");
    for run in [&query, &view] {
        assert_eq!((run.runs(), run.spawns()), (1, 1));
    }
    // The human form of the view is a table under the column names.
    let output = sandbox
        .command(&["query", "view", "accepted-table"])
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        text.starts_with(&format!(
            "| m | id |\n| --- | --- |\n| {} | REQ-A |\n",
            mid(1)
        )),
        "{text}"
    );
}

#[test]
fn a_query_naming_items_gets_only_their_rows() {
    let sandbox = sandbox();
    let run = sandbox.mara(&[
        "query",
        "execute",
        "accepted",
        "--id",
        "NEED-ONE",
        "--id",
        &mid(2),
    ]);
    assert_eq!(values(&run), [json!([mid(3), "NEED-ONE"])]);
    let run = sandbox.mara(&[
        "query", "execute", "accepted", "--id", "REQ-A", "--id", "NEED-ONE",
    ]);
    assert_eq!(values(&run).len(), 2);
    let run = sandbox.mara(&["query", "execute", "accepted", "--id", "REQ-NONE"]);
    assert_eq!(run.json["error"]["code"], "unknown-item", "{run:#?}");
    assert_eq!(run.runs(), 0);
}

#[test]
fn a_name_that_no_entry_has_is_refused_before_any_run() {
    let sandbox = sandbox();
    for (args, named) in [
        (&["query", "execute", "not_listed"][..], "`not_listed`"),
        (
            &["query", "execute", "accepted-table"],
            "`accepted-table` is a view",
        ),
        (
            &["query", "view", "retired-items"],
            "`retired-items` is an invariant",
        ),
        (
            &["query", "gate", "accepted", "--id", "REQ-A"],
            "`accepted` is a query",
        ),
    ] {
        let run = sandbox.mara(args);
        assert_eq!(run.status, 1, "{args:?}: {run:#?}");
        assert_eq!(run.json["error"]["code"], "unknown-entry", "{args:?}");
        let message = run.json["error"]["message"].as_str().unwrap();
        assert!(message.contains(named), "{args:?}: {message}");
        assert_eq!((run.runs(), run.spawns()), (0, 0), "{args:?}");
    }
}

#[test]
fn a_rule_added_between_queries_counts_in_the_second() {
    let sandbox = sandbox();
    assert_eq!(
        values(&sandbox.mara(&["query", "execute", "accepted"])).len(),
        2
    );
    let added = format!("{PROGRAM}accepted(m, i) :- item(m, _, i, \"draft\", _, _).\n");
    sandbox.write(".mara/rules/p.dl", &added);
    assert_eq!(
        values(&sandbox.mara(&["query", "execute", "accepted"])).len(),
        3
    );
}

/// Four named items: `REQ-A` without a subject row; `REQ-B` with a condition and an unavailable
/// row; `NEED-ONE` with only an unavailable row; `REQ-D` with nothing else.
const GATE: &str = r#".decl subject(m: symbol)
subject("M2"). subject("M3"). subject("M4").
.decl condition(m: symbol, why: symbol)
condition("M2", "broken").
.decl unknown(m: symbol)
unknown("M2"). unknown("M3").
"#;

fn gate_sandbox() -> Sandbox {
    let sandbox = Sandbox::new();
    let program = (2..=4).fold(GATE.to_owned(), |text, n| {
        text.replace(&format!("\"M{n}\""), &format!("\"{}\"", mid(n)))
    });
    let entry = "\n[gates.four]\nprogram = \".mara/rules/gate.dl\"\ndescription = \"d\"\n\
                 subjects = [\"subject\"]\nconditions = [\"condition\"]\n\
                 unavailable = [\"unknown\"]\n";
    sandbox.program("gate.dl", &program, entry);
    let d = item(
        4,
        "Requirement",
        "REQ-D",
        "Draft",
        "Delta",
        &[],
        "The body.",
    );
    sandbox.write("docs/b.mara.md", &format!("# B\n\n---\n\n{d}"));
    sandbox
}

fn gate(sandbox: &Sandbox, ids: &[&str]) -> Run {
    let mut args = vec!["query", "gate", "four"];
    for id in ids {
        args.extend(["--id", id]);
    }
    sandbox.mara(&args)
}

// @mara verifies REQ-PROJECT-AUTHORED-LOGIC
#[test]
fn a_gate_judges_each_named_item_by_its_rows() {
    let sandbox = gate_sandbox();
    let run = gate(&sandbox, &["REQ-A", "REQ-B", "NEED-ONE", "REQ-D"]);
    assert_eq!(run.status, 1, "{run:#?}");
    assert_eq!(
        run.json["gate"],
        json!({"name": "four", "outcome": "failed"})
    );
    let items = run.json["items"].as_array().unwrap();
    let judged: Vec<(&Value, &Value, &Value)> = items
        .iter()
        .map(|item| (&item["item"]["id"], &item["outcome"], &item["rows"]))
        .collect();
    let row = |relation: &str, role: &str, values: Value| json!({"relation": relation, "role": role, "values": values});
    assert_eq!(
        judged,
        [
            (&json!("REQ-A"), &json!("not-applicable"), &json!([])),
            (
                &json!("REQ-B"),
                &json!("failed"),
                &json!([row("condition", "condition", json!([mid(2), "broken"]))])
            ),
            (
                &json!("NEED-ONE"),
                &json!("unavailable"),
                &json!([row("unknown", "unavailable", json!([mid(3)]))])
            ),
            (
                &json!("REQ-D"),
                &json!("passed"),
                &json!([row("subject", "subject", json!([mid(4)]))])
            ),
        ]
    );
    assert_eq!((run.runs(), run.spawns()), (1, 1));
}

#[test]
fn a_gate_passes_only_when_every_named_item_passed() {
    let sandbox = gate_sandbox();
    let run = gate(&sandbox, &["NEED-ONE", "REQ-D"]);
    assert_eq!(
        (run.status, &run.json["gate"]["outcome"]),
        (1, &json!("unavailable")),
        "{run:#?}"
    );
    let run = gate(&sandbox, &["REQ-D"]);
    assert_eq!(
        (run.status, &run.json["gate"]["outcome"]),
        (0, &json!("passed")),
        "{run:#?}"
    );
    // An item named twice is judged once.
    let run = gate(&sandbox, &["REQ-D", &mid(4)]);
    assert_eq!(run.json["items"].as_array().unwrap().len(), 1, "{run:#?}");
}

#[test]
fn a_gate_request_that_names_no_item_is_refused_before_any_run() {
    let sandbox = gate_sandbox();
    let run = gate(&sandbox, &[]);
    assert_eq!(run.status, 2, "{run:#?}");
    assert_eq!(run.json["error"]["code"], "invalid-argument");
    assert_eq!((run.runs(), run.spawns()), (0, 0));
}

#[test]
fn a_failed_gate_does_not_change_validation() {
    let sandbox = gate_sandbox();
    let before = sandbox.validate();
    let files = sandbox.files();
    assert_eq!(
        gate(&sandbox, &["REQ-A", "REQ-B"]).json["gate"]["outcome"],
        "failed"
    );
    let after = sandbox.validate();
    assert_eq!(after.status, before.status);
    assert_eq!(after.json, before.json);
    assert!(sandbox.files() == files, "a file changed");
}

/// An entry that names a relation its program does not declare fails the request that evaluates
/// it, as a compile error does; a gate and its items are then unavailable. Other operations do not
/// refuse the project.
#[test]
fn an_entry_that_does_not_fit_its_program_fails_the_request_that_evaluates_it() {
    let sandbox = sandbox();
    let entries = entries()
        + "\n[queries.wrong]\nprogram = \".mara/rules/p.dl\"\nrelation = \"absent\"\n\
           description = \"d\"\n\n[gates.wrong-gate]\nprogram = \".mara/rules/p.dl\"\n\
           description = \"d\"\nsubjects = [\"accepted\"]\nconditions = [\"absent\"]\n";
    sandbox.program("p.dl", PROGRAM, &entries);
    let run = sandbox.mara(&["query", "execute", "wrong"]);
    assert_eq!(run.json["error"]["code"], "program-failed", "{run:#?}");
    let diagnostics = run.json["error"]["diagnostics"].as_array().unwrap();
    assert_eq!(
        diagnostics.len(),
        1,
        "only the entry's own problem: {run:#?}"
    );
    assert_eq!(diagnostics[0]["code"], "undeclared-relation");
    assert_eq!(run.runs(), 0);
    let run = sandbox.mara(&["query", "gate", "wrong-gate", "--id", "REQ-A"]);
    assert_eq!(run.status, 1, "{run:#?}");
    assert_eq!(run.json["gate"]["outcome"], "unavailable");
    assert_eq!(run.json["items"][0]["outcome"], "unavailable");
    assert_eq!(run.json["diagnostics"][0]["code"], "undeclared-relation");
    assert_eq!(
        values(&sandbox.mara(&["query", "execute", "accepted"])).len(),
        2
    );
    assert_eq!(sandbox.mara(&["item", "list"]).status, 0);
    assert_eq!(sandbox.mara(&["query", "list"]).status, 0);
}

/// A configuration with an error refuses the query operations, as every read.
#[test]
fn a_configuration_error_refuses_the_query_operations() {
    let sandbox = sandbox();
    let broken = entries() + "\n[queries.Bad]\nprogram = \".mara/rules/p.dl\"\n";
    sandbox.program("p.dl", PROGRAM, &broken);
    for args in [
        &["query", "list"][..],
        &["query", "execute", "accepted"],
        &[
            "query",
            "gate",
            "release",
            "--id",
            "REQ-A",
            "--input",
            "candidate=x",
        ],
    ] {
        let run = sandbox.mara(args);
        assert_eq!(run.status, 1, "{args:?}: {run:#?}");
        assert_eq!(
            run.json["error"]["code"], "invalid-project",
            "{args:?}: {run:#?}"
        );
        let diagnostics = run.json["error"]["diagnostics"].as_array().unwrap();
        assert!(!diagnostics.is_empty(), "{args:?}: {run:#?}");
        assert!(
            diagnostics.iter().all(|d| d["path"] == ".mara/config.toml"),
            "{args:?}: {run:#?}"
        );
        // A refusal, before any outcome: no gate, no item, no row.
        for member in ["gate", "items", "rows", "entries"] {
            assert!(run.json.get(member).is_none(), "{args:?}: {run:#?}");
        }
        assert_eq!((run.runs(), run.spawns()), (0, 0));
    }
}

/// A fault diagnostic larger than a page's budget for the inventory's diagnostics stays in the
/// gate's result, as in the failure of a query.
#[test]
fn a_gate_keeps_a_fault_diagnostic_of_any_size() {
    let sandbox = sandbox();
    let comment = "x".repeat(9000);
    let program = format!("{PROGRAM}condition(m) :- absent(m). //{comment}\n");
    let line = program.lines().count() as u64;
    sandbox.program("p.dl", &program, &entries());
    let args = [
        "query",
        "gate",
        "release",
        "--id",
        "REQ-A",
        "--input",
        "candidate=x",
    ];
    let run = sandbox.mara(&args);
    assert_eq!(run.status, 1, "{run:#?}");
    assert_eq!(run.json["gate"]["outcome"], "unavailable");
    assert_eq!(run.json["items"][0]["outcome"], "unavailable");
    assert_eq!(run.json["diagnostics_total"], 1, "{run:#?}");
    let shown = run.diagnostics();
    assert_eq!(shown.len(), 1, "{run:#?}");
    assert_eq!(
        (&shown[0]["code"], &shown[0]["path"], &shown[0]["line"]),
        (
            &json!("program-error"),
            &json!(".mara/rules/p.dl"),
            &json!(line)
        )
    );
    assert!(shown[0]["message"].as_str().unwrap().contains(&comment));
    let output = sandbox.command(&args).output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        text.contains("error[program-error]") && text.contains(&comment),
        "{text}"
    );
    let run = sandbox.mara(&["query", "execute", "accepted"]);
    assert_eq!(run.json["error"]["code"], "program-failed", "{run:#?}");
    let message = run.json["error"]["diagnostics"][0]["message"]
        .as_str()
        .unwrap();
    assert!(message.contains(&comment));
}

/// Rows are paged like every read: following the cursors gives each row once.
#[test]
fn query_rows_are_paged() {
    let sandbox = sandbox();
    let first = sandbox.mara(&["query", "execute", "accepted", "--limit", "1"]);
    assert_eq!(values(&first), [json!([mid(1), "REQ-A"])]);
    let cursor = first.json["next_cursor"].as_str().unwrap();
    let second = sandbox.mara(&[
        "query", "execute", "accepted", "--limit", "1", "--cursor", cursor,
    ]);
    assert_eq!(values(&second), [json!([mid(3), "NEED-ONE"])]);
    assert_eq!(second.json["next_cursor"], Value::Null);
    let other = sandbox.mara(&["query", "view", "accepted-table", "--cursor", cursor]);
    assert_eq!(other.json["error"]["code"], "stale-cursor", "{other:#?}");
}

/// Every row of the relation `n`, 120 of them, and none of `none`.
const MANY: &str = r#".include "mara.dl"
.decl n(t: symbol, x: number)
n(cat("a, ", to_string(x)), x) :- x = range(-60, 60).
.decl none(t: symbol)
none(t) :- n(t, x), x > 100.
.decl id(m: Mid)
id(m) :- item(m, _, _, _, _, _).
"#;

fn many() -> Sandbox {
    let entry = |table: &str, name: &str, relation: &str| {
        format!(
            "\n[{table}.{name}]\nprogram = \".mara/rules/p.dl\"\nrelation = \"{relation}\"\n\
             description = \"d\"\n"
        )
    };
    let entries = [
        entry("queries", "all", "n"),
        entry("views", "all-table", "n"),
        entry("queries", "empty", "none"),
        entry("queries", "ids", "id"),
        entry("queries", "absent", "nothing"),
    ];
    let sandbox = Sandbox::new();
    sandbox.program("p.dl", MANY, &entries.concat());
    sandbox
}

/// The names in the project's directory.
fn names(sandbox: &Sandbox) -> Vec<String> {
    let entries = std::fs::read_dir(sandbox.project()).unwrap();
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

// @mara verifies REQ-OUTPUT-FILE
#[test]
fn an_output_file_holds_the_values_of_every_page_in_order() {
    let sandbox = many();
    let read = |file: &str| -> Value {
        let text = std::fs::read_to_string(sandbox.project().join(file)).unwrap();
        assert!(text.ends_with("]\n"), "{text}");
        serde_json::from_str(&text).unwrap()
    };
    for (operation, name) in [("execute", "all"), ("view", "all-table")] {
        let first = sandbox.mara(&["query", operation, name, "--limit", "100"]);
        let cursor = first.json["next_cursor"].as_str().unwrap();
        let second = sandbox.mara(&["query", operation, name, "--cursor", cursor]);
        let paged = [values(&first), values(&second)].concat();
        assert_eq!(paged.len(), 120);

        let file = format!("{name}.json");
        let run = sandbox.mara(&["query", operation, name, "--output", &file]);
        assert_eq!(run.status, 0, "{run:#?}");
        assert_eq!(
            run.json,
            json!({
                "format_version": 1, "output": file, "rows_written": 120,
                "diagnostics": [], "diagnostics_total": 0,
            })
        );
        assert_eq!((run.runs(), run.spawns()), (1, 1));
        assert_eq!(read(&file), json!(paged));
    }
    // An empty relation, over the longer file.
    let run = sandbox.mara(&["query", "execute", "empty", "--output", "all.json"]);
    assert_eq!((run.status, &run.json["rows_written"]), (0, &json!(0)));
    assert_eq!(read("all.json"), json!([]));
    // Only the rows about the items named.
    let run = sandbox.mara(&[
        "query",
        "execute",
        "ids",
        "--id",
        "REQ-B",
        "--output=ids.json",
    ]);
    assert_eq!(run.status, 0, "{run:#?}");
    assert_eq!(read("ids.json"), json!([[mid(2)]]));
    let expected = [".mara", "all-table.json", "all.json", "docs", "ids.json"];
    assert_eq!(names(&sandbox), expected);
}

/// What the file does not hold is on stdout: a document that was refused as a whole.
// @mara verifies REQ-OUTPUT-FILE
#[test]
fn diagnostics_stay_out_of_the_output_file() {
    let sandbox = many();
    std::fs::write(sandbox.project().join("docs/b.mara.md"), b"# B\n\xff\n").unwrap();
    let args = ["query", "execute", "empty", "--output", "rows.json"];
    let run = sandbox.mara(&args);
    assert_eq!(run.status, 0, "{run:#?}");
    assert_eq!(run.with_code("invalid-utf8").len(), 1, "{run:#?}");
    let human = sandbox.command(&args).output().unwrap();
    let stdout = String::from_utf8(human.stdout).unwrap();
    assert!(
        stdout.starts_with("wrote 0 rows to rows.json\n"),
        "{stdout}"
    );
    assert!(stdout.contains("invalid-utf8"), "{stdout}");
    let file = sandbox.project().join("rows.json");
    assert_eq!(std::fs::read(file).unwrap(), b"[]\n");
}

// @mara verifies REQ-OUTPUT-FILE
#[test]
fn an_output_file_excludes_pages_and_other_operations() {
    let sandbox = many();
    let before = sandbox.files();
    let cursor = &sandbox.mara(&["query", "execute", "all"]).json["next_cursor"];
    for (operation, name) in [("execute", "all"), ("view", "all-table")] {
        for page in [["--limit", "5"], ["--cursor", cursor.as_str().unwrap()]] {
            let mut args = vec!["query", operation, name, "--output", "rows.json"];
            args.extend(page);
            let run = sandbox.mara(&args);
            assert_eq!((run.status, run.runs()), (2, 0), "{run:#?}");
            assert_eq!(run.json["error"]["code"], "invalid-argument");
            let message = run.json["error"]["message"].as_str().unwrap();
            assert!(message.contains(page[0]), "{message}");
        }
    }
    for args in [
        &["query", "gate", "g", "--output", "rows.json"][..],
        &["query", "report", "g", "--output", "rows.json"],
        &["query", "gate", "g", "--id=REQ-A", "--output=f"],
        &["query", "gate", "g", "--id=REQ-A", "--output", "f"],
        &["query", "report", "g", "--id=REQ-A", "--output=f"],
        &["query", "report", "g", "--id=REQ-A", "--output", "f"],
        &["query", "list", "--output", "rows.json"],
        &["item", "list", "--output", "rows.json"],
        &["query", "execute", "all", "--output", ""],
    ] {
        let run = sandbox.mara(args);
        assert_eq!(run.status, 2, "{run:#?}");
        assert_eq!(run.json["error"]["code"], "invalid-argument");
        let message = run.json["error"]["message"].as_str().unwrap();
        assert!(message.contains("`--output`"), "{message}");
    }
    assert!(sandbox.files() == before, "a file changed");
}

// @mara verifies REQ-OUTPUT-FILE
#[test]
fn a_failed_request_leaves_the_output_file_as_it_was() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let sandbox = many();
    sandbox.write("rows.json", "old");
    std::fs::create_dir(sandbox.project().join("directory")).unwrap();
    symlink("nowhere", sandbox.project().join("dangling")).unwrap();
    let before = names(&sandbox);
    for output in ["rows.json", "new.json"] {
        for (name, code) in [("absent", "program-failed"), ("missing", "unknown-entry")] {
            let run = sandbox.mara(&["query", "execute", name, "--output", output]);
            assert_eq!(run.status, 1, "{run:#?}");
            assert_eq!(run.json["error"]["code"], code);
        }
    }
    for output in ["directory", "dangling", "no/such.json", "/dev/null"] {
        let run = sandbox.mara(&["query", "execute", "all", "--output", output]);
        assert_eq!(run.status, 1, "{run:#?}");
        assert_eq!(run.json["error"]["code"], "io-error");
        let message = run.json["error"]["message"].as_str().unwrap();
        assert!(message.contains(output), "{message}");
    }
    let file = sandbox.project().join("rows.json");
    assert_eq!(std::fs::read(&file).unwrap(), b"old");
    assert_eq!(names(&sandbox), before);

    // The same path then takes the rows, through a link that stays, and keeps its mode.
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o640)).unwrap();
    let link = sandbox.project().join("link.json");
    symlink("rows.json", &link).unwrap();
    let run = sandbox.mara(&["query", "execute", "empty", "--output", "link.json"]);
    assert_eq!(run.status, 0, "{run:#?}");
    assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(std::fs::read(&file).unwrap(), b"[]\n");
    let mode = std::fs::metadata(&file).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o640);
}
