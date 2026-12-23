//! The scan hash of an export, which Mara computes: what keeps it, what changes it, and that no
//! caller can set it.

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

type Change = fn(&Project);

/// Makes each of `changes`, one after the other, each to one input of the scan. Both views then
/// report only that the scan differs, until the baseline is exported again.
#[track_caller]
fn each_differs(changes: &[(&str, Change)]) {
    let project = increment();
    let writer = fs::read_to_string(project.path().join(WRITER)).unwrap();
    let mut baseline = export(&project, "100");
    for (input, change) in changes {
        change(&project);
        // A loss that neither view may show.
        project.code(&[(WRITER, String::new())]);
        let compared = VIEWS.map(|view| view_as(&project, view, &baseline, "base", true));
        project.code(&[(WRITER, writer.clone())]);
        let again = export(&project, "100");
        for (view, rows) in VIEWS.iter().zip(&compared) {
            assert_eq!(unavailable(rows), ["scan-differs"], "{input}: {view}");
            assert_eq!(rows[0]["before"], property(&baseline, "scan"), "{input}");
            assert_eq!(rows[0]["after"], property(&again, "scan"), "{input}");
        }
        baseline = again;
    }
    assert!(findings(&project, &baseline).is_empty());
}

// @mara verifies REQ-SCAN-HASH
// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
#[test]
fn a_changed_setting_or_pin_makes_both_comparisons_unavailable() {
    each_differs(&[
        ("document patterns", |p| {
            replace(p, CONFIG, "[\"docs/", "[\"notes/*.mara.md\", \"docs/")
        }),
        ("code patterns", |p| {
            replace(p, CONFIG, "[\"crates/", "[\"tools/*.rs\", \"crates/")
        }),
        ("comment prefixes", |p| {
            replace(p, CONFIG, "[\"//\"]", "[\"//\", \"///\"]")
        }),
        ("grammar version", |p| {
            repin(p, "grammars", "0.24.3", mara::grammar::TAGS_FILE, "");
            replace(p, CONFIG, "0.24.2", "0.24.3");
        }),
        ("grammar checksum", |p| {
            let new = repin(p, "grammars", "0.24.3", mara::grammar::TAGS_FILE, "\n; x\n");
            replace(p, CONFIG, &checksum(p, "grammar"), &new);
        }),
        ("test query commit", |p| {
            let commit = "1".repeat(40);
            repin(p, "tests", &commit, mara::grammar::TESTS_FILE, "");
            replace(p, CONFIG, &"0".repeat(40), &commit);
        }),
        ("test query checksum", |p| {
            let commit = "1".repeat(40);
            let new = repin(p, "tests", &commit, mara::grammar::TESTS_FILE, "\n; x\n");
            replace(p, CONFIG, &checksum(p, "tests"), &new);
        }),
    ]);
}

// @mara verifies REQ-SCAN-HASH
// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
#[test]
fn a_changed_schema_or_rule_makes_both_comparisons_unavailable() {
    each_differs(&[
        ("schema", |p| append(p, ".mara/schema.toml", NOTE_TYPE)),
        ("rule", |p| {
            let rule = "\n.decl own(mid: Mid)\nown(M) :- item(M, _, _, _, _, _).\n";
            append(p, ".mara/rules/grounding.dl", rule)
        }),
        ("new program", |p| {
            append(p, ".mara/rules/own.dl", ".include \"mara.dl\"\n")
        }),
    ]);
}

// @mara verifies REQ-SCAN-HASH
// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
#[test]
fn a_changed_ignore_pattern_makes_both_comparisons_unavailable() {
    each_differs(&[
        ("root", |p| append(p, ".gitignore", "/generated/\n")),
        ("beside code", |p| {
            append(p, "crates/app/.gitignore", "/generated.rs\n")
        }),
        ("beside documents", |p| {
            append(p, "docs/.gitignore", "drafts/\n")
        }),
        ("second pattern", |p| append(p, ".gitignore", "*.orig\n")),
    ]);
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
        let mut rows = current.clone();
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
        (older("label"), &["baseline-format", "scan-differs"]),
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
