//! Lean's `verification-snapshot` query and `verification-changes` view through the real CLI, with
//! the Rust grammar and its test query. A baseline is exported, the project is edited, and the
//! export is compared with the project.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use serde_json::{Value, json};

use crate::results::project;
use crate::{Item, Project, accepted, draft, retired};

const WRITER: &str = "crates/app/src/writer.rs";
const READER: &str = "crates/app/src/reader.rs";
const REPLAY: &str = "REQ-EDIT-REPLAY";

/// Every row of `query <args>`, `limit` a page, by column name.
fn pages(project: &Project, limit: &str, args: &[&str]) -> Vec<BTreeMap<String, Value>> {
    let mut rows = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let mut command = vec!["query"];
        command.extend_from_slice(args);
        command.extend(["--limit", limit]);
        if let Some(cursor) = &cursor {
            command.extend(["--cursor", cursor]);
        }
        let run = project.mara(&command);
        assert_eq!(run.status, 0, "{run:#?}");
        let columns = run.json["query"]["columns"].as_array().unwrap().clone();
        for row in run.json["rows"].as_array().unwrap() {
            let values = row["values"].as_array().unwrap();
            let named = columns.iter().zip(values);
            rows.push(
                named
                    .map(|(column, value)| {
                        (column["name"].as_str().unwrap().to_owned(), value.clone())
                    })
                    .collect(),
            );
        }
        match run.json["next_cursor"].as_str() {
            Some(next) => cursor = Some(next.to_owned()),
            None => return rows,
        }
    }
}

const SNAPSHOT_COLUMNS: [&str; 12] = [
    "item",
    "record",
    "name",
    "value",
    "id",
    "status",
    "required",
    "revision",
    "path",
    "line",
    "suite",
    "declaration",
];

/// The export of the project as it is, as rows for the input `baseline`.
fn export(project: &Project, limit: &str) -> Vec<Value> {
    let args = [
        "execute",
        "verification-snapshot",
        "--input",
        "snapshot_revision=base",
        "--input",
        "snapshot_scan=scan",
    ];
    pages(project, limit, &args)
        .into_iter()
        .map(|row| SNAPSHOT_COLUMNS.map(|column| row[column].clone()).into())
        .collect()
}

/// `verification-changes` of the project against `baseline`, marked complete.
fn compare(project: &Project, baseline: &[Value]) -> Vec<BTreeMap<String, Value>> {
    compare_as(project, baseline, "base", "scan", true)
}

fn compare_as(
    project: &Project,
    baseline: &[Value],
    revision: &str,
    scan: &str,
    complete: bool,
) -> Vec<BTreeMap<String, Value>> {
    view_as(
        project,
        "verification-changes",
        baseline,
        revision,
        scan,
        complete,
    )
}

/// The rows of `view` for `baseline`, exported as `revision` and compared with the scan `scan`.
fn view_as(
    project: &Project,
    view: &str,
    baseline: &[Value],
    revision: &str,
    scan: &str,
    complete: bool,
) -> Vec<BTreeMap<String, Value>> {
    let baseline = project.input("baseline", &json!(baseline));
    let revision = format!("baseline_revision={revision}");
    let scan = format!("snapshot_scan={scan}");
    let mut args = vec!["view", view];
    for input in [&baseline, &revision, "snapshot_revision=now", &scan] {
        args.extend(["--input", input]);
    }
    if complete {
        args.extend(["--complete", "baseline"]);
    }
    pages(project, "100", &args)
}

/// The findings of a comparison that is complete: each as `outcome change id origin_id: before ->
/// after`.
#[track_caller]
fn findings(project: &Project, baseline: &[Value]) -> Vec<String> {
    let rows = compare(project, baseline);
    let (status, findings): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| row["id"] == "");
    assert_eq!(status.len(), 1, "{status:#?}");
    assert_eq!(status[0]["outcome"], "complete", "{status:#?}");
    let text =
        |row: &BTreeMap<String, Value>, column: &str| row[column].as_str().unwrap().to_owned();
    let mut found: Vec<String> = findings
        .iter()
        .map(|row| {
            // A revision is a hash.
            let short = |column| {
                let value = text(row, column);
                match value.len() == 64 {
                    true => "<revision>".to_owned(),
                    false => value,
                }
            };
            format!(
                "{} {} {} {}: {} -> {}",
                text(row, "outcome"),
                text(row, "change"),
                text(row, "id"),
                text(row, "origin_id"),
                short("before"),
                short("after"),
            )
        })
        .collect();
    found.sort();
    found
}

/// The one row whose `change` is `change`.
#[track_caller]
fn only<'a>(
    rows: &'a [BTreeMap<String, Value>],
    change: &str,
    id: &str,
) -> &'a BTreeMap<String, Value> {
    let found: Vec<_> = rows
        .iter()
        .filter(|row| row["change"] == change && row["id"] == id)
        .collect();
    assert_eq!(found.len(), 1, "{change} {id}: {rows:#?}");
    found[0]
}

/// A test function `name`, marked with each of `markers`.
fn test(name: &str, markers: &[&str]) -> String {
    let markers: String = (markers.iter())
        .map(|marker| format!("// @mara {marker}\n"))
        .collect();
    format!("{markers}#[test]\nfn {name}() {{}}\n\n")
}

fn replay() -> Vec<Item> {
    vec![
        accepted("GOAL-SAFE"),
        accepted(REPLAY).link("Contributes to", "GOAL-SAFE"),
        accepted("REQ-OTHER").link("Contributes to", "GOAL-SAFE"),
    ]
}

/// The issue's fixture: a writer and a reader test verify REQ-EDIT-REPLAY.
fn increment() -> Project {
    let mut project = project();
    project.write(&replay());
    project.code(&[
        (
            WRITER,
            test("checkout_writer", &["verifies REQ-EDIT-REPLAY"]),
        ),
        (READER, test("reader", &["verifies REQ-EDIT-REPLAY"])),
        (
            "crates/app/src/other.rs",
            test("other", &["verifies REQ-OTHER"]),
        ),
    ]);
    assert!(project.validate().is_empty());
    project
}

// @mara verifies REQ-LEAN-VERIFICATION-CHANGES
// @mara verifies REQ-LEAN-VERIFICATION-SNAPSHOT
#[test]
fn a_lost_test_is_named_while_another_one_still_verifies_the_requirement() {
    let project = increment();
    let baseline = export(&project, "100");
    assert!(findings(&project, &baseline).is_empty());

    project.code(&[(WRITER, test("checkout_writer", &[]))]);
    assert!(project.validate().is_empty());
    let gaps = project.rows("view", "verification-gaps", &["--input", "path=."]);
    assert!(gaps.is_empty(), "{gaps:?}");
    let rows = compare(&project, &baseline);
    assert_eq!(rows.len(), 2, "{rows:#?}");
    let mid = &project.mara(&["get", REPLAY]).json["node"]["mid"];
    assert_eq!(
        json!(only(&rows, "link-lost", REPLAY)),
        json!({
            "item": mid, "id": REPLAY, "outcome": "loss", "change": "link-lost",
            "origin": mid, "origin_id": REPLAY, "decision": "", "relation": "verifies",
            "before": "checkout_writer", "before_path": WRITER, "before_line": 3,
            "after": "", "after_path": "", "after_line": 0, "via": REPLAY,
        })
    );
}

// @mara verifies REQ-LEAN-LINK-IDENTITY
#[test]
fn an_unrelated_check_does_not_replace_a_lost_one() {
    let lost = "loss link-lost REQ-EDIT-REPLAY REQ-EDIT-REPLAY: checkout_writer -> ";
    let marker = ["verifies REQ-EDIT-REPLAY"];
    let project = increment();
    let baseline = export(&project, "100");
    let other = "crates/app/src/unrelated.rs";
    // In another file, with the old test deleted or unmarked.
    for writer in [String::new(), test("checkout_writer", &[])] {
        project.code(&[(WRITER, writer), (other, test("unrelated", &marker))]);
        assert_eq!(findings(&project, &baseline), [lost]);
    }
    // In the same file, while the old test is still there.
    let both = test("checkout_writer", &[]) + &test("unrelated", &marker);
    project.code(&[(WRITER, both), (other, String::new())]);
    assert_eq!(findings(&project, &baseline), [lost]);
    // Of the same name in another file, while the old test is still there.
    project.code(&[
        (WRITER, test("checkout_writer", &[])),
        (other, test("checkout_writer", &marker)),
    ]);
    assert_eq!(findings(&project, &baseline), [lost]);
    // On a test of the same name, or in the same file, that the baseline had without the marker.
    for (before, after) in [
        (
            [
                test("checkout_writer", &marker),
                test("checkout_writer", &[]),
            ],
            [String::new(), test("checkout_writer", &marker)],
        ),
        (
            [
                test("checkout_writer", &marker) + &test("second", &[]),
                String::new(),
            ],
            [test("second", &marker), String::new()],
        ),
    ] {
        let write = |[writer, unrelated]: [String; 2]| {
            project.code(&[(WRITER, writer), (other, unrelated)]);
        };
        write(before);
        let baseline = export(&project, "100");
        write(after);
        assert_eq!(findings(&project, &baseline), [lost]);
    }
    // On a test that the baseline already linked to another requirement.
    project.code(&[
        (WRITER, String::new()),
        (other, String::new()),
        (
            "crates/app/src/other.rs",
            test("other", &["verifies REQ-OTHER", "verifies REQ-EDIT-REPLAY"]),
        ),
    ]);
    assert_eq!(findings(&project, &baseline), [lost]);
}

// @mara verifies REQ-LEAN-VERIFICATION-CHANGES
#[test]
fn a_marker_that_names_something_else_is_a_retargeted_link() {
    let project = increment();
    let baseline = export(&project, "100");
    for (marker, outcome, after) in [
        ("verifies REQ-OTHER", "loss", "verifies REQ-OTHER"),
        (
            "implements REQ-EDIT-REPLAY",
            "loss",
            "implements REQ-EDIT-REPLAY",
        ),
        (
            "enforces REQ-EDIT-REPLAY",
            "review",
            "enforces REQ-EDIT-REPLAY",
        ),
    ] {
        project.code(&[(WRITER, test("checkout_writer", &[marker]))]);
        assert_eq!(
            findings(&project, &baseline),
            [format!(
                "{outcome} link-retargeted {REPLAY} {REPLAY}: checkout_writer -> {after}"
            )]
        );
    }
}

// @mara verifies REQ-LEAN-LINK-IDENTITY
#[test]
fn shifted_lines_and_identifiable_moves_give_no_finding() {
    let mut project = project();
    let mut items = replay();
    items.push(accepted("ADR-LOG").link("Justifies", REPLAY));
    project.write(&items);
    let marker = ["verifies REQ-EDIT-REPLAY"];
    let writer = test("checkout_writer", &marker)
        + "mod a {\n"
        + &test("same", &marker)
        + "}\n"
        + "mod b {\n"
        + &test("same", &marker)
        + "}\n";
    project.code(&[
        (WRITER, writer.clone()),
        (READER, test("reader", &["verifies REQ-OTHER"])),
    ]);
    let baseline = export(&project, "100");
    assert!(findings(&project, &baseline).is_empty());

    project.code(&[(WRITER, format!("//! Shifted.\n\n{writer}"))]);
    assert!(findings(&project, &baseline).is_empty());

    fs::remove_file(project.path().join(WRITER)).unwrap();
    project.code(&[("crates/app/tests/replay.rs", writer)]);
    assert!(findings(&project, &baseline).is_empty());

    // Moving an item rewrites the links in it and to it, which changes both revisions.
    let revision = |id| project.mara(&["get", id]).json["node"]["revision"].clone();
    let before = [revision("ADR-LOG"), revision(REPLAY)];
    for (id, path) in [
        ("ADR-LOG", "docs/decisions/log.mara.md"),
        (REPLAY, "docs/requirements.mara.md"),
    ] {
        let moved = project.mara(&["item", "move", id, path]);
        assert_eq!(moved.status, 0, "{moved:#?}");
    }
    let after = [revision("ADR-LOG"), revision(REPLAY)];
    assert!(before[0] != after[0] && before[1] != after[1]);
    assert!(findings(&project, &baseline).is_empty());
}

// @mara verifies REQ-LEAN-LINK-IDENTITY
#[test]
fn a_link_that_several_could_be_is_ambiguous() {
    let marker = ["verifies REQ-EDIT-REPLAY"];
    let project = increment();
    let baseline = export(&project, "100");
    let ambiguous = |before: &str, after: &str| {
        format!("ambiguous link-unclear {REPLAY} {REPLAY}: {before} -> {after}")
    };
    // Renamed, or replaced by another test.
    project.code(&[(WRITER, test("writer_replays", &marker))]);
    assert_eq!(
        findings(&project, &baseline),
        [ambiguous("checkout_writer", "writer_replays")]
    );
    // The same name in two new places.
    project.code(&[
        (WRITER, String::new()),
        ("crates/app/src/a.rs", test("checkout_writer", &marker)),
        ("crates/app/src/b.rs", test("checkout_writer", &marker)),
    ]);
    let rows = compare(&project, &baseline);
    let paths: Vec<_> = (rows.iter())
        .filter(|row| row["change"] == "link-unclear")
        .map(|row| row["after_path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["crates/app/src/a.rs", "crates/app/src/b.rs"]);
}

// @mara verifies REQ-LEAN-LINK-IDENTITY
#[test]
fn without_a_grammar_only_the_same_line_is_the_same_link() {
    let mut project = Project::from_template("lean");
    project.write(&replay());
    let two = "// @mara verifies REQ-EDIT-REPLAY\nfn a() {}\n// @mara verifies REQ-EDIT-REPLAY\n";
    project.code(&[
        ("src/a.rs", two.to_owned()),
        ("src/b.rs", "// @mara verifies REQ-EDIT-REPLAY\n".to_owned()),
    ]);
    let baseline = export(&project, "100");
    assert!(findings(&project, &baseline).is_empty());
    let unclear = format!("ambiguous link-unclear {REPLAY} {REPLAY}:  -> ");
    // One of the two markers is gone. Either could be.
    project.code(&[(
        "src/a.rs",
        two.replacen("// @mara verifies REQ-EDIT-REPLAY", "", 1),
    )]);
    assert_eq!(
        findings(&project, &baseline),
        [unclear.clone(), unclear.clone()]
    );
    project.code(&[("src/a.rs", two.to_owned()), ("src/b.rs", String::new())]);
    assert_eq!(
        findings(&project, &baseline),
        [format!("loss link-lost {REPLAY} {REPLAY}:  -> ")]
    );
    project.code(&[("src/c.rs", "// @mara verifies REQ-EDIT-REPLAY\n".to_owned())]);
    assert_eq!(findings(&project, &baseline), [unclear]);
}

// @mara verifies REQ-LEAN-VERIFICATION-CHANGES
#[test]
fn a_deleted_or_retired_contract_keeps_its_baseline_identity() {
    let mut project = increment();
    let baseline = export(&project, "100");
    let mid = project.mara(&["get", "REQ-OTHER"]).json["node"]["mid"].clone();
    project.write(&replay()[..2]);
    fs::remove_file(project.path().join("crates/app/src/other.rs")).unwrap();
    assert!(project.validate().is_empty());
    let rows = compare(&project, &baseline);
    assert_eq!(rows.len(), 3, "{rows:#?}");
    for change in ["contract-removed", "link-lost"] {
        let row = only(&rows, change, "REQ-OTHER");
        assert_eq!(row["item"], mid);
        assert_eq!(row["outcome"], "loss");
        assert_eq!(row["after_path"], "");
    }
    assert_eq!(
        only(&rows, "contract-removed", "REQ-OTHER")["before_path"],
        "docs/items.mara.md"
    );

    project.code(&[(
        "crates/app/src/other.rs",
        test("other", &["verifies REQ-OTHER"]),
    )]);
    for (item, state) in [
        (draft("REQ-OTHER"), "draft"),
        (retired("REQ-OTHER"), "retired"),
    ] {
        let mut items = replay();
        items[2] = item.link("Contributes to", "GOAL-SAFE");
        project.write(&items);
        assert_eq!(
            findings(&project, &baseline),
            [format!(
                "loss contract-retired REQ-OTHER REQ-OTHER: accepted -> {state}"
            )]
        );
    }
}

// @mara verifies REQ-LEAN-VERIFICATION-CHANGES
#[test]
fn weaker_enforcement_is_a_loss_and_stronger_is_none() {
    let mut project = project();
    let write = |project: &mut Project, requirement: Option<&str>, decision: Option<&str>| {
        let mut items = [
            accepted("REQ-A").link("Contributes to", "GOAL-G"),
            accepted("ADR-A"),
        ];
        for (item, level) in items.iter_mut().zip([requirement, decision]) {
            if let Some(level) = level {
                *item = item.clone().field("Enforcement", level);
            }
        }
        let [requirement, decision] = items;
        project.write(&[accepted("GOAL-G"), requirement, decision]);
    };
    project.code(&[(WRITER, test("a", &["enforces REQ-A", "enforces ADR-A"]))]);
    write(&mut project, Some("Structural"), Some("Structural"));
    let strong = export(&project, "100");
    write(&mut project, None, Some("Behavioral"));
    let weak = export(&project, "100");
    assert_eq!(
        findings(&project, &strong),
        [
            "loss enforcement-weakened ADR-A ADR-A: structural -> behavioral",
            "loss enforcement-weakened REQ-A REQ-A: structural -> any",
            "review decision-changed ADR-A ADR-A: <revision> -> <revision>",
        ]
    );
    write(&mut project, Some("Behavioral"), None);
    assert_eq!(
        findings(&project, &weak),
        [
            "loss enforcement-weakened ADR-A ADR-A: behavioral -> none",
            "review decision-changed ADR-A ADR-A: <revision> -> <revision>",
        ]
    );
    write(&mut project, Some("Structural"), Some("Structural"));
    assert_eq!(
        findings(&project, &weak),
        ["review decision-changed ADR-A ADR-A: <revision> -> <revision>"]
    );
}

// @mara verifies REQ-LEAN-VERIFICATION-CHANGES
#[test]
fn a_new_or_wider_waiver_names_its_risk_and_decision() {
    let mut project = increment();
    let mut items = replay();
    let risk = |status: fn(&str) -> Item| status("RISK-GAP").field("Kind", "verification-gap");
    items.push(risk(accepted).link("Threatens", "REQ-OTHER"));
    items.push(draft("ADR-WAIVE").link("Accepts", "RISK-GAP"));
    project.write(&items);
    let baseline = export(&project, "100");
    items[4] = accepted("ADR-WAIVE").link("Accepts", "RISK-GAP");
    project.write(&items);
    assert_eq!(
        findings(&project, &baseline),
        ["loss waiver-added REQ-OTHER RISK-GAP:  -> RISK-GAP"]
    );
    let rows = compare(&project, &baseline);
    let added = only(&rows, "waiver-added", "REQ-OTHER");
    assert_eq!(added["decision"], "ADR-WAIVE");
    assert_eq!(
        added["via"],
        "REQ-OTHER threatened_by RISK-GAP accepted_by ADR-WAIVE"
    );

    let baseline = export(&project, "100");
    items[3] = items[3].clone().link("Threatens", REPLAY);
    project.write(&items);
    assert_eq!(
        findings(&project, &baseline),
        [
            "loss waiver-expanded REQ-EDIT-REPLAY RISK-GAP: RISK-GAP -> RISK-GAP",
            "review waiver-changed REQ-OTHER RISK-GAP: <revision> -> <revision>",
        ]
    );

    // Another decision accepts the same risk.
    let baseline = export(&project, "100");
    items.push(accepted("ADR-AGAIN").link("Accepts", "RISK-GAP"));
    project.write(&items);
    assert_eq!(
        findings(&project, &baseline),
        [
            "review waiver-changed REQ-EDIT-REPLAY ADR-AGAIN:  -> RISK-GAP",
            "review waiver-changed REQ-OTHER ADR-AGAIN:  -> RISK-GAP",
        ]
    );
    // An operational risk waives nothing, and a waiver that ends is no loss.
    let baseline = export(&project, "100");
    items[3] = accepted("RISK-GAP")
        .field("Kind", "Operational")
        .link("Threatens", "REQ-OTHER");
    project.write(&items);
    assert!(findings(&project, &baseline).is_empty());
}

fn governed() -> Vec<Item> {
    vec![
        accepted("GOAL-SAFE"),
        accepted("REQ-PARENT").link("Contributes to", "GOAL-SAFE"),
        accepted("REQ-CHILD").link("Decomposes", "REQ-PARENT"),
        accepted("REQ-APART").link("Contributes to", "GOAL-SAFE"),
        accepted("ADR-LOG").link("Justifies", "REQ-PARENT"),
        accepted("ADR-GOAL").link("Justifies", "GOAL-SAFE"),
    ]
}

// @mara verifies REQ-LEAN-DECISION-CHANGES
#[test]
fn a_changed_decision_reaches_the_descendants_it_governs() {
    let mut project = project();
    project.write(&governed());
    let baseline = export(&project, "100");
    let mut items = governed();
    items[4] = items[4].clone().title("Append to a log and never sync it");
    project.write(&items);
    let changed = |id| format!("review decision-changed {id} ADR-LOG: <revision> -> <revision>");
    assert_eq!(
        findings(&project, &baseline),
        [
            changed("ADR-LOG"),
            changed("REQ-CHILD"),
            changed("REQ-PARENT")
        ]
    );
    let rows = compare(&project, &baseline);
    let child = only(&rows, "decision-changed", "REQ-CHILD");
    assert_eq!(child["decision"], "ADR-LOG");
    assert_eq!(
        child["via"],
        "REQ-CHILD decomposes REQ-PARENT justified_by ADR-LOG"
    );
    let revision = &project.mara(&["get", "ADR-LOG"]).json["node"]["revision"];
    assert_eq!(&child["after"], revision);

    // Retired, then deleted, with the decision that governs through the goal.
    let mut items = governed();
    items[5] = retired("ADR-GOAL").link("Justifies", "GOAL-SAFE");
    project.write(&items);
    let through_goal = ["ADR-GOAL", "REQ-APART", "REQ-CHILD", "REQ-PARENT"];
    assert_eq!(
        findings(&project, &baseline),
        through_goal
            .map(|id| format!("review decision-retired {id} ADR-GOAL: accepted -> retired"))
    );
    project.write(&governed()[..5]);
    assert_eq!(
        findings(&project, &baseline),
        through_goal.map(|id| format!("review decision-removed {id} ADR-GOAL: accepted -> "))
    );
    let rows = compare(&project, &baseline);
    assert_eq!(
        only(&rows, "decision-removed", "REQ-CHILD")["via"],
        "REQ-CHILD decomposes REQ-PARENT contributes_to GOAL-SAFE justified_by ADR-GOAL"
    );
}

// @mara verifies REQ-LEAN-DECISION-CHANGES
#[test]
fn a_detached_decision_names_the_link_that_broke() {
    let mut project = project();
    project.write(&governed());
    let baseline = export(&project, "100");
    // The child names another basis. Its decision did not change.
    let mut items = governed();
    items[2] = accepted("REQ-CHILD").link("Contributes to", "GOAL-SAFE");
    project.write(&items);
    assert_eq!(
        findings(&project, &baseline),
        ["review decision-detached REQ-CHILD REQ-CHILD: REQ-CHILD decomposes REQ-PARENT -> "]
    );
    // The decision drops the parent.
    let mut items = governed();
    items[4] = accepted("ADR-LOG").link("Justifies", "REQ-APART");
    project.write(&items);
    let detached =
        |id| format!("review decision-detached {id} ADR-LOG: ADR-LOG justifies REQ-PARENT -> ");
    let changed = |id| format!("review decision-changed {id} ADR-LOG: <revision> -> <revision>");
    assert_eq!(
        findings(&project, &baseline),
        [
            changed("ADR-LOG"),
            changed("REQ-APART"),
            detached("REQ-CHILD"),
            detached("REQ-PARENT"),
        ]
    );
    // The goal between them is retired: its own status broke the path.
    let mut items = governed();
    items[0] = retired("GOAL-SAFE");
    project.write(&items);
    let found = findings(&project, &baseline);
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(
        (found.iter()).all(|row| row.contains(" GOAL-SAFE: REQ-") && row.contains("detached")),
        "{found:?}"
    );
}

// @mara verifies REQ-LEAN-DECISION-CHANGES
#[test]
fn a_cycle_of_ancestors_still_gives_the_shortest_path() {
    let mut project = project();
    let items = |title: &str| {
        [
            accepted("REQ-A").link("Decomposes", "REQ-B"),
            accepted("REQ-B").link("Derives from", "REQ-A"),
            accepted("ADR-D").title(title).link("Justifies", "REQ-A"),
        ]
    };
    project.write(&items("One"));
    let baseline = export(&project, "100");
    project.write(&items("Two"));
    let rows = compare(&project, &baseline);
    assert_eq!(rows.len(), 4, "{rows:#?}");
    assert_eq!(
        only(&rows, "decision-changed", "REQ-B")["via"],
        "REQ-B derives_from REQ-A justified_by ADR-D"
    );
}

/// The `change` of every row, which must all be `unavailable`.
#[track_caller]
fn unavailable(rows: &[BTreeMap<String, Value>]) -> Vec<&str> {
    assert!(!rows.is_empty());
    rows.iter()
        .map(|row| {
            assert_eq!(row["outcome"], "unavailable", "{rows:#?}");
            row["change"].as_str().unwrap()
        })
        .collect()
}

// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
#[test]
fn evidence_that_is_missing_or_does_not_fit_is_unavailable() {
    let project = increment();
    let baseline = export(&project, "100");
    // A finding that no outcome below may show.
    project.code(&[(WRITER, String::new())]);
    let edit = |name: &str, value: Option<&str>| -> Vec<Value> {
        (baseline.iter())
            .filter(|row| row[2] != name || row[1] != "snapshot" || value.is_some())
            .map(|row| {
                let mut row = row.clone();
                if let Some(value) = value.filter(|_| row[2] == name && row[1] == "snapshot") {
                    row[3] = value.into();
                }
                row
            })
            .collect()
    };
    let mut mixed = baseline.clone();
    mixed.push(edit("revision", Some("other"))[4].clone());
    for (rows, reasons) in [
        (Vec::new(), &["baseline-missing"][..]),
        (
            baseline[..baseline.len() - 1].to_vec(),
            &["baseline-truncated"],
        ),
        (baseline[6..].to_vec(), &["baseline-missing"]),
        (edit("records", None), &["baseline-property"]),
        // 0.4.1-rc.1 called documents complete that it had not read, and counted identical tests once.
        (edit("format", Some("1")), &["baseline-format"]),
        (edit("code", Some("incomplete")), &["baseline-code"]),
        (
            edit("documents", Some("incomplete")),
            &["baseline-documents"],
        ),
        (mixed, &["baseline-property", "baseline-revision"]),
    ] {
        assert_eq!(unavailable(&compare(&project, &rows)), reasons);
    }
    for (revision, scan, complete, reason) in [
        ("other", "scan", true, "baseline-revision"),
        ("base", "other", true, "scan-differs"),
        ("base", "scan", false, "baseline-not-complete"),
    ] {
        for view in ["verification-changes", "test-changes"] {
            let rows = view_as(&project, view, &baseline, revision, scan, complete);
            assert_eq!(unavailable(&rows), [reason], "{view}");
        }
    }
    assert_eq!(findings(&project, &baseline).len(), 1);
}

// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
// @mara verifies REQ-LEAN-VERIFICATION-SNAPSHOT
#[test]
fn a_file_that_cannot_be_read_on_either_side_makes_the_comparison_unavailable() {
    assert_ne!(
        // SAFETY: `geteuid` has no preconditions.
        unsafe { libc::geteuid() },
        0,
        "this case needs a user without CAP_DAC_OVERRIDE"
    );
    let project = increment();
    let whole = export(&project, "100");
    fs::write(project.path().join("docs/more.mara.md"), "# More\n").unwrap();
    for (hidden, kind) in [(READER, "code"), ("docs/more.mara.md", "documents")] {
        let hidden = project.path().join(hidden);
        fs::set_permissions(&hidden, fs::Permissions::from_mode(0o000)).unwrap();
        let candidate = compare(&project, &whole);
        let partial = export(&project, "100");
        fs::set_permissions(&hidden, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(unavailable(&candidate), [format!("candidate-{kind}")]);
        assert_eq!(
            unavailable(&compare(&project, &partial)),
            [format!("baseline-{kind}")]
        );
    }
    assert!(findings(&project, &whole).is_empty());
}

// @mara verifies REQ-LEAN-VERIFICATION-SNAPSHOT
// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
#[test]
fn every_page_together_is_the_export_and_an_empty_project_has_a_complete_one() {
    let mut project = increment();
    let baseline = export(&project, "100");
    assert_eq!(export(&project, "3"), baseline);
    let records = baseline.iter().filter(|row| row[1] != "snapshot").count();
    let property = |rows: &[Value], name: &str| {
        let row = rows
            .iter()
            .find(|row| row[1] == "snapshot" && row[2] == name);
        row.unwrap()[3].as_str().unwrap().to_owned()
    };
    assert_eq!(property(&baseline, "records"), records.to_string());
    // One page of several is no whole export.
    assert_eq!(
        unavailable(&compare(&project, &baseline[..8])),
        ["baseline-truncated"]
    );

    fs::remove_file(project.path().join("docs/items.mara.md")).unwrap();
    for file in [WRITER, READER, "crates/app/src/other.rs"] {
        fs::remove_file(project.path().join(file)).unwrap();
    }
    let empty = export(&project, "2");
    assert_eq!(empty.len(), 6, "{empty:?}");
    assert_eq!(property(&empty, "records"), "0");
    assert!(findings(&project, &empty).is_empty());
    // Everything is lost against the first export, and nothing against the empty one.
    assert_eq!(findings(&project, &baseline).len(), 5);
    project.write(&replay());
    assert!(findings(&project, &empty).is_empty());
}

/// The place and reason that the only row of each view gives for a document that was not read, on
/// the side `side`.
#[track_caller]
fn unread(project: &Project, baseline: &[Value], side: &str) -> (String, String, i64) {
    let kind = if side == "before" {
        "baseline-documents"
    } else {
        "candidate-documents"
    };
    let place = |rows: &[BTreeMap<String, Value>]| {
        assert_eq!(unavailable(rows), [kind]);
        let text = |column: &str| rows[0][column].as_str().unwrap().to_owned();
        let line = rows[0][&format!("{side}_line")].as_i64().unwrap();
        (text(side), text(&format!("{side}_path")), line)
    };
    let contracts = place(&compare(project, baseline));
    let tests = view_as(project, "test-changes", baseline, "base", "scan", true);
    assert_eq!(contracts, place(&tests));
    contracts
}

// @mara verifies REQ-LEAN-COMPARISON-UNAVAILABLE
// @mara verifies REQ-LEAN-VERIFICATION-SNAPSHOT
// @mara verifies REQ-UNAVAILABLE-NOT-PARTIAL
#[test]
fn a_document_that_is_no_text_makes_the_comparison_unavailable_until_it_is_repaired() {
    let project = increment();
    let whole = export(&project, "100");
    let items = "docs/items.mara.md";
    let read = fs::read(project.path().join(items)).unwrap();
    let lines = read.iter().filter(|&&byte| byte == b'\n').count() as i64;
    let broken = [&read[..], b"\xff"].concat();
    // A new document could hold a new obligation. An existing one would look deleted.
    for (path, contents, line) in [
        ("docs/new.mara.md", b"\xff".to_vec(), 1),
        (items, broken, lines + 1),
    ] {
        fs::write(project.path().join(path), contents).unwrap();
        let place = ("invalid-utf8".to_owned(), path.to_owned(), line);
        assert_eq!(unread(&project, &whole, "after"), place);
        let args = [
            "query",
            "execute",
            "verification-snapshot",
            "--input",
            "snapshot_revision=base",
            "--input",
            "snapshot_scan=scan",
        ];
        let diagnostics = project.mara(&args).json["diagnostics"].clone();
        assert_eq!(diagnostics.as_array().unwrap().len(), 1, "{diagnostics}");
        assert_eq!(
            (
                &diagnostics[0]["code"],
                &diagnostics[0]["path"],
                &diagnostics[0]["line"]
            ),
            (&json!("invalid-utf8"), &json!(path), &json!(line))
        );
        let partial = export(&project, "100");
        match path == items {
            true => fs::write(project.path().join(items), &read).unwrap(),
            false => fs::remove_file(project.path().join(path)).unwrap(),
        }
        assert_eq!(unread(&project, &partial, "before"), place);
        assert!(findings(&project, &whole).is_empty());
    }

    // An error in the contents of a document that was read is validation's to report.
    fs::write(
        project.path().join("docs/new.mara.md"),
        "# New\n\n[gone](#01M7D8DZ2663WP3A0399999999)\n",
    )
    .unwrap();
    assert!(!project.validate().is_empty());
    assert!(findings(&project, &whole).is_empty());
    // Code is read as bytes, so a comment can hold any.
    let mut writer = fs::read(project.path().join(WRITER)).unwrap();
    writer.extend(b"// \xff\n");
    fs::write(project.path().join(WRITER), writer).unwrap();
    assert!(findings(&project, &whole).is_empty());
    assert!(test_findings(&project, &whole).is_empty());
}

/// The findings of `test-changes`, which must be complete: each as `outcome change: before place
/// (kept of before) -> after place (candidates)`.
#[track_caller]
fn test_findings(project: &Project, baseline: &[Value]) -> Vec<String> {
    let rows = view_as(project, "test-changes", baseline, "base", "scan", true);
    let (status, rows): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| row["change"] == "");
    assert_eq!(status.len(), 1, "{status:#?}");
    assert_eq!(status[0]["outcome"], "complete", "{status:#?}");
    let tests = |rows: &[Value]| rows.iter().filter(|row| row[1] == "test").count();
    assert_eq!(status[0]["before_count"], tests(baseline));
    assert_eq!(status[0]["after_count"], tests(&export(project, "100")));
    let place = |row: &BTreeMap<String, Value>, side: &str| {
        let text = |column: &str| row[column].as_str().unwrap().to_owned();
        let path = text(&format!("{side}_path"));
        let path = path
            .strip_prefix("crates/app/src/")
            .unwrap_or(&path)
            .to_owned();
        let suite = text(&format!("{side}_suite"));
        format!(
            "{path}:{} {suite}/{}",
            row[&format!("{side}_line")],
            text(side)
        )
    };
    let mut found: Vec<String> = (rows.iter())
        .map(|row| {
            if row["change"] == "test-shortfall" {
                let (gone, new) = (&row["before_count"], &row["after_count"]);
                let outcome = row["outcome"].as_str().unwrap();
                let shared = place(row, "before");
                return format!("{outcome} test-shortfall: {shared} ({gone} gone, {new} new)");
            }
            let after = match row["candidates"].as_i64().unwrap() {
                0 => String::new(),
                1 => format!(" -> {} ({})", place(row, "after"), row["after_count"]),
                several => format!(" -> {several} like {}", place(row, "after")),
            };
            format!(
                "{} {}: {} ({} of {}){after}",
                row["outcome"].as_str().unwrap(),
                row["change"].as_str().unwrap(),
                place(row, "before"),
                row["kept_count"],
                row["before_count"],
            )
        })
        .collect();
    found.sort();
    found
}

/// `writer.rs` with an unlinked test beside the linked one of [`increment`].
fn unlinked() -> (Project, String, Vec<Value>) {
    let project = increment();
    let writer = test("checkout_writer", &["verifies REQ-EDIT-REPLAY"]) + &test("rejects", &[]);
    project.code(&[(WRITER, writer.clone())]);
    let baseline = export(&project, "100");
    assert!(test_findings(&project, &baseline).is_empty());
    (project, writer, baseline)
}

// @mara verifies REQ-LEAN-TEST-CHANGES
#[test]
fn a_lost_test_that_no_contract_links_is_named() {
    let (project, writer, baseline) = unlinked();
    let removed = "loss test-removed: writer.rs:6 /rejects (0 of 1)";
    let without = test("checkout_writer", &["verifies REQ-EDIT-REPLAY"]);
    project.code(&[(WRITER, without.clone())]);
    assert_eq!(test_findings(&project, &baseline), [removed]);
    // The links are as they were.
    assert!(findings(&project, &baseline).is_empty());

    // Another test keeps the number of tests: in another file it is no candidate, in the same file
    // it could be the old one under a new name.
    let other = "crates/app/src/unrelated.rs";
    project.code(&[(other, test("unrelated", &[]))]);
    assert_eq!(test_findings(&project, &baseline), [removed]);
    project.code(&[
        (WRITER, without.clone() + &test("refuses", &[])),
        (other, String::new()),
    ]);
    assert_eq!(
        test_findings(&project, &baseline),
        ["ambiguous test-unclear: writer.rs:6 /rejects (0 of 1) -> writer.rs:6 /refuses (1)"]
    );
    let several = without + &test("refuses", &[]) + &test("denies", &[]);
    project.code(&[(WRITER, several)]);
    assert_eq!(
        test_findings(&project, &baseline),
        ["ambiguous test-unclear: writer.rs:6 /rejects (0 of 1) -> 2 like writer.rs:0 /"]
    );

    // A shifted line, a new test and a test in a new body are no loss.
    let shifted =
        format!("//! Shifted.\n\n{writer}").replace("fn rejects() {}", "fn rejects() { run(); }");
    project.code(&[(WRITER, shifted), (other, test("unrelated", &[]))]);
    assert!(test_findings(&project, &baseline).is_empty());
}

// @mara verifies REQ-LEAN-TEST-CHANGES
#[test]
fn a_moved_test_is_reviewed_because_its_runner_may_not_find_it() {
    let (project, writer, baseline) = unlinked();
    // `archived.rs` is still scanned. Whether anything runs it, source does not say.
    project.code(&[
        (WRITER, String::new()),
        ("crates/app/src/archived.rs", writer),
    ]);
    assert_eq!(
        test_findings(&project, &baseline),
        [
            "review test-moved: writer.rs:3 /checkout_writer (0 of 1) -> archived.rs:3 /checkout_writer (1)",
            "review test-moved: writer.rs:6 /rejects (0 of 1) -> archived.rs:6 /rejects (1)",
        ]
    );
    // The link moved with its test, which is no loss of the contract.
    assert!(findings(&project, &baseline).is_empty());

    // Two places that it could have moved to, and one that two tests could have moved to.
    project.code(&[
        ("crates/app/src/archived.rs", test("rejects", &[])),
        (
            WRITER,
            test("checkout_writer", &["verifies REQ-EDIT-REPLAY"]),
        ),
        ("crates/app/src/b.rs", test("rejects", &[])),
    ]);
    assert_eq!(
        test_findings(&project, &baseline),
        ["ambiguous test-unclear: writer.rs:6 /rejects (0 of 1) -> 2 like :0 /rejects"]
    );
    let two = export(&project, "100");
    project.code(&[
        ("crates/app/src/archived.rs", String::new()),
        ("crates/app/src/b.rs", String::new()),
        ("crates/app/src/c.rs", test("rejects", &[])),
    ]);
    assert_eq!(
        test_findings(&project, &two),
        [
            "ambiguous test-unclear: archived.rs:2 /rejects (0 of 1) -> c.rs:2 /rejects (1)",
            "ambiguous test-unclear: b.rs:2 /rejects (0 of 1) -> c.rs:2 /rejects (1)",
            "loss test-shortfall: :0 /rejects (2 gone, 1 new)",
        ]
    );
}

/// A new test hides one lost test at most: when more are gone, the view also reports a loss.
// @mara verifies REQ-LEAN-TEST-CHANGES
#[test]
fn a_new_test_does_not_hide_that_several_are_lost() {
    let project = increment();
    let tests = |names: &[&str]| -> String { names.iter().map(|name| test(name, &[])).collect() };
    let losses = |project: &Project, baseline: &[Value]| -> Vec<String> {
        let mut found = test_findings(project, baseline);
        found.retain(|row| row.starts_with("loss"));
        found
    };
    // By file: other names.
    project.code(&[(WRITER, tests(&["a", "b", "c"]))]);
    let baseline = export(&project, "100");
    project.code(&[(WRITER, tests(&["d", "e"]))]);
    let found = test_findings(&project, &baseline);
    assert_eq!(found.len(), 4, "{found:#?}");
    assert_eq!(
        losses(&project, &baseline),
        ["loss test-shortfall: writer.rs:0 / (3 gone, 2 new)"]
    );
    // As many new tests as lost ones could be all of them.
    project.code(&[(WRITER, tests(&["d", "e", "f"]))]);
    assert!(losses(&project, &baseline).is_empty());

    // By name: identical tests, of which one is left in another file.
    let one = "#[test] fn same() {}";
    project.code(&[(WRITER, [one; 5].join("\n"))]);
    let baseline = export(&project, "100");
    let other = "crates/app/src/b.rs";
    project.code(&[(WRITER, String::new()), (other, one.to_owned())]);
    assert_eq!(
        test_findings(&project, &baseline),
        [
            "ambiguous test-unclear: writer.rs:1 /same (0 of 5) -> b.rs:1 /same (1)",
            "loss test-shortfall: :0 /same (5 gone, 1 new)",
        ]
    );
    // One of five is left in the file, beside one new test.
    project.code(&[
        (WRITER, format!("{one}\n{}", tests(&["new"]))),
        (other, String::new()),
    ]);
    assert_eq!(
        losses(&project, &baseline),
        ["loss test-shortfall: writer.rs:0 / (4 gone, 1 new)"]
    );
}

/// A renamed module gives each test of it a new suite. Each keeps its own candidate.
// @mara verifies REQ-LEAN-TEST-CHANGES
#[test]
fn a_renamed_suite_pairs_each_test_by_its_name() {
    let project = increment();
    let module = |name: &str| format!("mod {name} {{\n{}{}}}\n", test("a", &[]), test("b", &[]));
    project.code(&[(WRITER, module("old"))]);
    let baseline = export(&project, "100");
    project.code(&[(WRITER, module("new"))]);
    assert_eq!(
        test_findings(&project, &baseline),
        [
            "ambiguous test-unclear: writer.rs:3 old/a (0 of 1) -> writer.rs:3 new/a (1)",
            "ambiguous test-unclear: writer.rs:6 old/b (0 of 1) -> writer.rs:6 new/b (1)",
        ]
    );
}

/// Two tests with one name on one line, as for two platforms, are two tests of the export too.
// @mara verifies REQ-LEAN-TEST-CHANGES
// @mara verifies REQ-LEAN-VERIFICATION-SNAPSHOT
#[test]
fn fewer_identical_tests_are_a_loss_wherever_their_lines_are() {
    let project = increment();
    let one = "#[test] fn same() {}";
    project.code(&[(WRITER, format!("{one} {one}\n"))]);
    let baseline = export(&project, "100");
    let occurrences: Vec<&Value> = (baseline.iter())
        .filter(|row| row[1] == "test" && row[8] == WRITER)
        .map(|row| &row[3])
        .collect();
    assert_eq!(occurrences, ["1", "2"]);
    for unchanged in [format!("\n\n{one} {one}\n"), format!("{one}\n{one}\n")] {
        project.code(&[(WRITER, unchanged)]);
        assert!(test_findings(&project, &baseline).is_empty());
    }
    project.code(&[(WRITER, format!("{one}\n"))]);
    let reduced = "writer.rs:1 /same (1 of 2)";
    assert_eq!(
        test_findings(&project, &baseline),
        [format!("loss test-reduced: {reduced}")]
    );
    // A new test beside the one that is left keeps the number of tests in the file.
    project.code(&[(WRITER, format!("{one}\n#[test] fn other() {{}}\n"))]);
    assert_eq!(
        test_findings(&project, &baseline),
        [format!(
            "ambiguous test-unclear: {reduced} -> writer.rs:2 /other (1)"
        )]
    );
    // One of the two moved.
    project.code(&[
        (WRITER, format!("{one}\n")),
        ("crates/app/src/b.rs", format!("{one}\n")),
    ]);
    assert_eq!(
        test_findings(&project, &baseline),
        [format!("review test-moved: {reduced} -> b.rs:1 /same (1)")]
    );
}
