//! The scan hash of an export, which Mara computes: what keeps it, what changes it, that no caller
//! can set it, and how both views explain two different ones.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::{
    REPLAY, VIEWS, WRITER, export, findings, increment, property, replay, test, test_findings,
    unavailable, view_as,
};
use crate::{Project, accepted};

const CONFIG: &str = ".mara/config.toml";

/// A type that the lean schema does not have.
const NOTE_TYPE: &str = "\n[types.note]\nid_prefix = \"NOTE-\"\ndescription = \"A note.\"\n";

/// Replaces `old` in the project's file at `path`, which holds it, by `new`.
#[track_caller]
fn replace(project: &Project, path: &str, old: &str, new: &str) {
    let path = project.path().join(path);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(old), "{old}");
    fs::write(path, text.replacen(old, new, 1)).unwrap();
}

/// Adds `text` to the project's file at `path`, new or not.
fn append(project: &Project, path: &str, text: &str) {
    let path = project.path().join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let before = fs::read_to_string(&path).unwrap_or_default();
    fs::write(path, before + text).unwrap();
}

fn scan(project: &Project) -> String {
    property(&export(project, "100"), "scan")
}

// @mara verifies REQ-SCAN-HASH
// @mara verifies REQ-LEAN-VERIFICATION-SNAPSHOT
#[test]
fn another_path_revision_or_edit_of_the_contents_keeps_the_hash() {
    let mut project = increment();
    let baseline = export(&project, "100");
    let hash = property(&baseline, "scan");
    assert!(
        hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
        "{hash}"
    );
    // The same files in another temporary directory.
    assert_eq!(scan(&increment()), hash);

    let run = project.mara(&[
        "query",
        "execute",
        "verification-snapshot",
        "--limit=100",
        "--input=snapshot_revision=other",
    ]);
    let rows: Vec<Value> = (run.json["rows"].as_array().unwrap().iter())
        .map(|row| row["values"].clone())
        .collect();
    assert_eq!(property(&rows, "revision"), "other");
    assert_eq!(property(&rows, "scan"), hash);

    // Code, tests and documents: edited, added, and in a new directory.
    let mut items = replay();
    items.push(accepted("REQ-NEW").link("Contributes to", "GOAL-SAFE"));
    project.write(&items);
    append(&project, "docs/more/page.mara.md", "# More\n");
    append(&project, "crates/new/src/lib.rs", "pub fn new() {}\n");
    append(&project, WRITER, &test("another", &["verifies REQ-NEW"]));
    assert_eq!(scan(&project), hash);
    assert!(findings(&project, &baseline).is_empty());
    assert!(test_findings(&project, &baseline).is_empty());

    // What is no setting, no pattern, or a pattern where no input can be.
    replace(
        &project,
        CONFIG,
        "[documents]",
        "# Documents.\n\n[documents]",
    );
    append(&project, ".gitignore", "# Nothing yet.\r\n\r\n");
    append(&project, "assets/.gitignore", "*.psd\n");
    assert_eq!(scan(&project), hash);
}

/// Caches a copy of the pinned files of `kind`, `grammars` or `tests`, as `version`, with `text`
/// added to the file `name`, and gives the text of the copy's checksum.
fn repin(project: &Project, kind: &str, version: &str, name: &str, text: &str) -> String {
    let versions = project.root().join("home/.cache/mara").join(kind);
    let versions = versions.join("rust");
    let only = |directory: &Path| {
        let mut entries = fs::read_dir(directory).unwrap();
        entries.next().unwrap().unwrap().path()
    };
    let pinned = only(&only(&versions));
    let mut changed = fs::read(pinned.join(name)).unwrap();
    changed.extend(text.bytes());
    let checksum = match kind {
        "grammars" => {
            let wasm = fs::read(pinned.join(mara::grammar::WASM_FILE)).unwrap();
            mara::grammar::checksum(&wasm, &changed)
        }
        _ => mara_engine::hash::Hash::of_bytes(&changed),
    }
    .to_string();
    let copy = versions.join(version).join(&checksum);
    fs::create_dir_all(&copy).unwrap();
    for file in fs::read_dir(&pinned).unwrap() {
        let file = file.unwrap();
        fs::copy(file.path(), copy.join(file.file_name())).unwrap();
    }
    fs::write(copy.join(name), changed).unwrap();
    checksum
}

/// The text of the pin's checksum in the configuration's line that starts with `key`.
fn checksum(project: &Project, key: &str) -> String {
    let config = fs::read_to_string(project.path().join(CONFIG)).unwrap();
    let line = config.lines().find(|line| line.starts_with(key)).unwrap();
    line.split("blake3:").nth(1).unwrap()[..64].to_owned()
}

/// The rows that explain `scan-differs`, each as `change: before -> after`, with the path after an
/// `@`. Every row must be `unavailable`, and `scan-differs` must hold the hash of `baseline` and
/// `after`, the project's own.
#[track_caller]
fn explained(rows: &[BTreeMap<String, Value>], baseline: &[Value], after: &str) -> Vec<String> {
    let changes = unavailable(rows);
    let text =
        |row: &BTreeMap<String, Value>, column: &str| row[column].as_str().unwrap().to_owned();
    let mut found = Vec::new();
    for (change, row) in changes.into_iter().zip(rows) {
        if change == "scan-differs" {
            assert_eq!(text(row, "before"), property(baseline, "scan"));
            assert_eq!(text(row, "after"), after);
            continue;
        }
        let side = |side: &str| match text(row, &format!("{side}_path")) {
            path if path.is_empty() => text(row, side),
            path => format!("{}@{path}", text(row, side)),
        };
        found.push(format!("{change}: {} -> {}", side("before"), side("after")));
    }
    assert_eq!(found.len() + 1, rows.len(), "{rows:#?}");
    found
}

/// What both views say of `baseline` and the project: the same rows, all `unavailable`.
#[track_caller]
fn both_explain(project: &Project, baseline: &[Value]) -> Vec<String> {
    let hash = scan(project);
    let [links, tests] = VIEWS.map(|view| {
        let rows = view_as(project, view, baseline, "base", true);
        explained(&rows, baseline, &hash)
    });
    assert_eq!(links, tests);
    links
}

/// The row for the setting `name`, whose value was `before` and is `after`.
fn modified(name: &str, before: &str, after: &str) -> String {
    let side = |value| format!("{name} = {value}@{CONFIG}");
    format!("scan-input-modified: {} -> {}", side(before), side(after))
}

type Change = fn(&Project);

/// Makes each of `changes`, one after the other, each to one input of the scan. Both views then
/// report only that the scan differs and its explanation, until the baseline is exported again.
#[track_caller]
fn each_differs(changes: &[(&str, Change, Vec<String>)]) {
    let project = increment();
    let writer = fs::read_to_string(project.path().join(WRITER)).unwrap();
    let mut baseline = export(&project, "100");
    for (input, change, expected) in changes {
        change(&project);
        // A loss that neither view may show.
        project.code(&[(WRITER, String::new())]);
        assert_eq!(both_explain(&project, &baseline), *expected, "{input}");
        project.code(&[(WRITER, writer.clone())]);
        baseline = export(&project, "100");
    }
    assert!(findings(&project, &baseline).is_empty());
}

// @mara verifies REQ-SCAN-HASH
// @mara verifies REQ-SCAN-CHANGES
// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
#[test]
fn a_changed_setting_or_pin_makes_both_comparisons_unavailable() {
    let rust = |key: &str| format!("code.languages.rust.{key}");
    let pinned = |checksum: &str| format!("\"blake3:{checksum}\"");
    // The checksums that the changes below pin, as a project of the same files has them.
    let other = increment();
    let grammar = checksum(&other, "grammar");
    let new_grammar = repin(
        &other,
        "grammars",
        "0.24.3",
        mara::grammar::TAGS_FILE,
        "\n; x\n",
    );
    let commit = "1".repeat(40);
    let tests = checksum(&other, "tests");
    let new_tests = repin(
        &other,
        "tests",
        &commit,
        mara::grammar::TESTS_FILE,
        "\n; x\n",
    );
    each_differs(&[
        (
            "document patterns",
            |p| replace(p, CONFIG, "[\"docs/", "[\"notes/*.mara.md\", \"docs/"),
            vec![modified(
                "documents.include",
                "[\"docs/**/*.mara.md\"]",
                "[\"notes/*.mara.md\", \"docs/**/*.mara.md\"]",
            )],
        ),
        (
            "code patterns",
            |p| replace(p, CONFIG, "[\"crates/", "[\"tools/*.rs\", \"crates/"),
            vec![modified(
                &rust("include"),
                "[\"crates/**/*.rs\"]",
                "[\"tools/*.rs\", \"crates/**/*.rs\"]",
            )],
        ),
        (
            "comment prefixes",
            |p| replace(p, CONFIG, "[\"//\"]", "[\"//\", \"///\"]"),
            vec![modified(
                &rust("comment_prefixes"),
                "[\"//\"]",
                "[\"//\", \"///\"]",
            )],
        ),
        (
            "grammar version",
            |p| {
                repin(p, "grammars", "0.24.3", mara::grammar::TAGS_FILE, "");
                replace(p, CONFIG, "0.24.2", "0.24.3");
            },
            vec![modified(
                &rust("grammar.version"),
                "\"0.24.2\"",
                "\"0.24.3\"",
            )],
        ),
        (
            "grammar checksum",
            |p| {
                let new = repin(p, "grammars", "0.24.3", mara::grammar::TAGS_FILE, "\n; x\n");
                replace(p, CONFIG, &checksum(p, "grammar"), &new);
            },
            vec![modified(
                &rust("grammar.checksum"),
                &pinned(&grammar),
                &pinned(&new_grammar),
            )],
        ),
        (
            "test query commit",
            |p| {
                let commit = "1".repeat(40);
                repin(p, "tests", &commit, mara::grammar::TESTS_FILE, "");
                replace(p, CONFIG, &"0".repeat(40), &commit);
            },
            vec![modified(
                &rust("tests.commit"),
                &format!("\"{}\"", "0".repeat(40)),
                &format!("\"{commit}\""),
            )],
        ),
        (
            "test query checksum",
            |p| {
                let commit = "1".repeat(40);
                let new = repin(p, "tests", &commit, mara::grammar::TESTS_FILE, "\n; x\n");
                replace(p, CONFIG, &checksum(p, "tests"), &new);
            },
            vec![modified(
                &rust("tests.checksum"),
                &pinned(&tests),
                &pinned(&new_tests),
            )],
        ),
    ]);
}

// @mara verifies REQ-SCAN-HASH
// @mara verifies REQ-SCAN-CHANGES
// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
#[test]
fn a_changed_schema_or_rule_makes_both_comparisons_unavailable() {
    let own = ".mara/rules/own.dl";
    each_differs(&[
        (
            "schema",
            |p| append(p, ".mara/schema.toml", NOTE_TYPE),
            vec![
                "scan-input-modified: schema@.mara/schema.toml -> schema@.mara/schema.toml".into(),
            ],
        ),
        (
            "rule",
            |p| {
                let rule = "\n.decl own(mid: Mid)\nown(M) :- item(M, _, _, _, _, _).\n";
                append(p, ".mara/rules/grounding.dl", rule)
            },
            vec![
                "scan-input-modified: program@.mara/rules/grounding.dl -> \
                 program@.mara/rules/grounding.dl"
                    .into(),
            ],
        ),
        (
            "new program",
            |p| append(p, ".mara/rules/own.dl", ".include \"mara.dl\"\n"),
            vec![format!("scan-input-added:  -> program@{own}")],
        ),
        (
            "removed program",
            |p| fs::remove_file(p.path().join(".mara/rules/own.dl")).unwrap(),
            vec![format!("scan-input-removed: program@{own} -> ")],
        ),
    ]);
}

// @mara verifies REQ-SCAN-HASH
// @mara verifies REQ-SCAN-CHANGES
// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
#[test]
fn a_changed_ignore_pattern_makes_both_comparisons_unavailable() {
    let added = |path: &str| vec![format!("scan-input-added:  -> gitignore@{path}")];
    each_differs(&[
        (
            "root",
            |p| append(p, ".gitignore", "/generated/\n"),
            added(".gitignore"),
        ),
        (
            "beside code",
            |p| append(p, "crates/app/.gitignore", "/generated.rs\n"),
            added("crates/app/.gitignore"),
        ),
        (
            "beside documents",
            |p| append(p, "docs/.gitignore", "drafts/\n"),
            added("docs/.gitignore"),
        ),
        (
            "second pattern",
            |p| append(p, ".gitignore", "*.orig\n"),
            vec!["scan-input-modified: gitignore@.gitignore -> gitignore@.gitignore".into()],
        ),
        (
            "no pattern left",
            |p| fs::write(p.path().join("docs/.gitignore"), "# None.\n").unwrap(),
            vec!["scan-input-removed: gitignore@docs/.gitignore -> ".into()],
        ),
    ]);
}

/// A project whose JavaScript patterns reach every directory, as those of `code add javascript` do.
fn with_javascript() -> Project {
    let project = increment();
    let language = "\n[code.languages.javascript]\n\
                    include = [\"**/*.js\", \"**/*.mjs\", \"**/*.cjs\", \"**/*.jsx\"]\n\
                    comment_prefixes = [\"//\"]\n";
    append(&project, CONFIG, language);
    append(&project, "src/app.js", "// @mara implements REQ-OTHER\n");
    project
}

/// What `python3 -m venv` writes since 3.13, as far as Mara reads it.
fn create_venv(project: &Project) {
    append(project, ".venv/.gitignore", "# Created by venv.\n*\n");
    append(
        project,
        ".venv/lib/python3.14/site-packages/tool/tool.js",
        "tool();\n",
    );
}

// @mara verifies REQ-SCAN-CHANGES
// @mara verifies REQ-SCAN-HASH
#[test]
fn an_environment_in_one_checkout_is_named_unless_both_ignore_it() {
    let baseline = export(&with_javascript(), "100");
    let project = with_javascript();
    create_venv(&project);
    assert_eq!(
        both_explain(&project, &baseline),
        ["scan-input-added:  -> gitignore@.venv/.gitignore"]
    );
    // The same export the other way round: the environment is gone.
    let with_venv = export(&project, "100");
    assert_eq!(
        both_explain(&with_javascript(), &with_venv),
        ["scan-input-removed: gitignore@.venv/.gitignore -> "]
    );

    let [clean, project] = [(); 2].map(|()| with_javascript());
    for project in [&clean, &project] {
        append(project, ".gitignore", ".venv/\n");
    }
    create_venv(&project);
    let baseline = export(&clean, "100");
    assert_eq!(export(&project, "100"), baseline);
    assert!(findings(&project, &baseline).is_empty());
    assert!(test_findings(&project, &baseline).is_empty());
}

// @mara verifies REQ-SCAN-CHANGES
#[test]
fn every_change_between_two_scans_has_a_row() {
    let project = with_javascript();
    let baseline = export(&project, "100");
    replace(&project, CONFIG, "\"**/*.mjs\", ", "");
    append(&project, ".mara/rules/invariants.dl", "\n// Edited.\n");
    let program = "program@.mara/rules/invariants.dl";
    let patterns = modified(
        "code.languages.javascript.include",
        "[\"**/*.js\", \"**/*.mjs\", \"**/*.cjs\", \"**/*.jsx\"]",
        "[\"**/*.js\", \"**/*.cjs\", \"**/*.jsx\"]",
    );
    assert_eq!(
        both_explain(&project, &baseline),
        [
            patterns,
            format!("scan-input-modified: {program} -> {program}")
        ]
    );
}

/// `rows` without those that `drop` selects, as another export that states its number of records.
fn without(rows: &[Value], drop: impl Fn(&Value) -> bool) -> Vec<Value> {
    let mut rows: Vec<Value> = rows.iter().filter(|row| !drop(row)).cloned().collect();
    let records = rows.iter().filter(|row| row[1] != "snapshot").count();
    let stated = |row: &&mut Value| row[1] == "snapshot" && row[2] == "records";
    rows.iter_mut().find(stated).unwrap()[3] = json!(records.to_string());
    rows
}

/// Whether `row` of an export names something that the scan hash covers.
pub fn is_scan_input(row: &Value) -> bool {
    row[1].as_str().unwrap().starts_with("snapshot-")
}

// @mara verifies REQ-SCAN-CHANGES
// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
#[test]
fn a_baseline_that_may_lack_scan_inputs_gives_no_cause() {
    let project = increment();
    let whole = export(&project, "100");
    // The first exports of format 3 did not list the inputs.
    let older = without(&whole, is_scan_input);
    assert!(older.len() < whole.len());
    assert!(findings(&project, &older).is_empty());
    assert!(test_findings(&project, &older).is_empty());

    // One lost input, which would look added, in an export that is no longer whole.
    let lost = whole.iter().position(is_scan_input).unwrap();
    let truncated = [&whole[..lost], &whole[lost + 1..]].concat();
    append(&project, ".mara/schema.toml", NOTE_TYPE);
    let unknown = "scan-cause-unknown:  -> ";
    assert_eq!(both_explain(&project, &older), [unknown]);
    for view in VIEWS {
        let rows = view_as(&project, view, &truncated, "base", true);
        assert_eq!(
            unavailable(&rows),
            ["baseline-truncated", "scan-cause-unknown", "scan-differs"],
            "{view}"
        );
    }
}

// @mara verifies REQ-SCAN-HASH
#[test]
fn a_caller_cannot_supply_the_hash() {
    let project = increment();
    let baseline = export(&project, "100");
    append(&project, ".mara/schema.toml", NOTE_TYPE);
    let label = format!("snapshot_scan={}", property(&baseline, "scan"));
    let rows = project.input("baseline", &json!(baseline));
    let export = ["execute", "verification-snapshot"];
    let compared = ["--input", &rows, "--input", "baseline_revision=base"];
    let compared = [&compared[..], &["--complete", "baseline"]].concat();
    let views = VIEWS.map(|view| [&["view", view][..], &compared].concat());
    for request in [&export[..], &views[0], &views[1]] {
        let revision = ["--input", "snapshot_revision=now"];
        let run = project.mara(&[&["query"], request, &revision, &["--input", &label]].concat());
        assert_eq!(run.status, 1, "{request:?}: {run:#?}");
        assert_eq!(run.json["error"]["code"], "unlisted-input", "{request:?}");
        assert_eq!(run.json["rows"], Value::Null, "{request:?}");
    }
}

/// 0.4.1-rc.2 wrote format 2 with whatever its caller called the scan.
// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
#[test]
fn a_baseline_with_a_callers_label_is_unavailable_even_when_the_label_is_the_hash() {
    let project = increment();
    let current = export(&project, "100");
    let older = |label: &str| -> Vec<Value> {
        let mut rows = without(&current, is_scan_input);
        for row in rows.iter_mut().filter(|row| row[1] == "snapshot") {
            match row[2].as_str().unwrap() {
                "format" => row[3] = json!("2"),
                "scan" => row[3] = json!(label),
                _ => {}
            }
        }
        rows
    };
    for (baseline, reasons) in [
        (older(&property(&current, "scan")), &["baseline-format"][..]),
        (
            older("label"),
            &["baseline-format", "scan-cause-unknown", "scan-differs"],
        ),
    ] {
        for view in VIEWS {
            let rows = view_as(&project, view, &baseline, "base", true);
            assert_eq!(unavailable(&rows), reasons, "{view}");
        }
    }
    assert!(findings(&project, &current).is_empty());
}

// @mara verifies REQ-LEAN-VERIFICATION-CHANGES
// @mara verifies REQ-LEAN-TEST-CHANGES
#[test]
fn a_removed_linked_test_is_a_loss_in_both_comparisons_under_one_scan() {
    let project = increment();
    let baseline = export(&project, "100");
    fs::remove_file(project.path().join(WRITER)).unwrap();
    assert_eq!(scan(&project), property(&baseline, "scan"));
    assert_eq!(
        findings(&project, &baseline),
        [format!(
            "loss link-lost {REPLAY} {REPLAY}: checkout_writer -> "
        )]
    );
    assert_eq!(
        test_findings(&project, &baseline),
        ["loss test-removed: writer.rs:3 /checkout_writer (0 of 1)"]
    );
}

/// One command exports a project of more rows than a page holds, and both views take its file as it
/// is.
// @mara verifies REQ-OUTPUT-FILE
// @mara verifies REQ-LEAN-VERIFICATION-SNAPSHOT
#[test]
fn the_output_file_of_an_export_is_a_complete_baseline() {
    let project = increment();
    let rows = export(&project, "100").len();
    let tests: String = (rows..501).map(|n| test(&format!("t{n}"), &[])).collect();
    append(&project, "crates/app/src/many.rs", &tests);
    let paged = export(&project, "100");
    assert_eq!(paged.len(), 501);

    let file = project.root().join("saved.json");
    let output = format!("--output={}", file.display());
    let run = project.mara(&[
        "query",
        "execute",
        "verification-snapshot",
        "--input=snapshot_revision=base",
        &output,
    ]);
    assert_eq!(
        (run.status, &run.json["rows_written"]),
        (0, &json!(501)),
        "{run:#?}"
    );
    let saved: Vec<Value> = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(saved, paged);
    let input = format!("--input=baseline=@{}", file.display());
    for view in VIEWS {
        let run = project.mara(&[
            "query",
            "view",
            view,
            &input,
            "--complete=baseline",
            "--input=baseline_revision=base",
            "--input=snapshot_revision=now",
        ]);
        let rows = run.json["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 1, "{view}: {run:#?}");
        assert!(
            rows[0]["values"]
                .as_array()
                .unwrap()
                .contains(&json!("complete")),
            "{run:#?}"
        );
    }
}
