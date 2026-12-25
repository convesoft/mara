//! Lean rules through the real CLI with Rust comment indexing enabled.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::{Project, accepted, draft, retired, rows};

fn markers(links: &[&str]) -> String {
    format!("// @mara {}\n", links.join("\n// @mara "))
}

// @mara verifies REQ-LEAN-GROUNDING
// @mara verifies REQ-LEAN-ENFORCEMENT
#[test]
fn grounding_follows_code_links_but_implements_alone_is_no_check() {
    let mut project = Project::from_template("lean");
    project.write(&[
        accepted("GOAL-LOGIN"),
        accepted("REQ-EXAMPLE").link("Contributes to", "GOAL-LOGIN"),
        accepted("ADR-LOGIN").link("Justifies", "REQ-EXAMPLE"),
        accepted("RISK-LOGIN").link("Threatens", "REQ-EXAMPLE"),
    ]);
    assert_eq!(
        project.validate(),
        BTreeSet::from([("requirement-enforced".into(), "REQ-EXAMPLE".into())])
    );
    for (marker, state, checks) in [
        ("// @mara verifies REQ-EXAMPLE\n", "behavioral", "1"),
        ("", "unenforced", "0"),
    ] {
        project.code(&[(
            "src/lib.rs",
            format!("// @mara implements REQ-EXAMPLE\n{marker}"),
        )]);
        let errors = project.validate();
        if marker.is_empty() {
            assert_eq!(
                errors,
                BTreeSet::from([("requirement-enforced".into(), "REQ-EXAMPLE".into())])
            );
        } else {
            assert!(errors.is_empty(), "{errors:?}");
        }
        for (view, args, role) in [
            ("grounding", ["--id", "REQ-EXAMPLE"], "self"),
            ("file-grounding", ["--input", "path=src/"], "attached"),
        ] {
            let context: BTreeSet<_> = project
                .rows("view", view, &args)
                .into_iter()
                .map(|row| row[1..3].to_vec())
                .collect();
            assert_eq!(
                context,
                rows(&[
                    [role, "REQ-EXAMPLE"],
                    ["goal", "GOAL-LOGIN"],
                    ["adr", "ADR-LOGIN"],
                    ["risk", "RISK-LOGIN"],
                ])
            );
        }
        assert_eq!(
            project.rows("view", "enforcement-map", &[]),
            rows(&[
                [
                    "REQ-EXAMPLE",
                    "REQ-EXAMPLE",
                    "requirement",
                    "accepted",
                    "any",
                    state,
                    "0",
                    checks,
                    "1",
                    "no"
                ],
                [
                    "ADR-LOGIN",
                    "ADR-LOGIN",
                    "decision",
                    "accepted",
                    "none",
                    "n/a",
                    "0",
                    "0",
                    "0",
                    "no"
                ]
            ])
        );
    }
}

// @mara verifies REQ-LEAN-VERIFICATION-GAPS
// @mara verifies REQ-LEAN-ENFORCEMENT
#[test]
fn behavioral_checks_allow_verifies_but_structural_checks_require_enforces() {
    let mut project = Project::from_template("lean");
    let requirement = ("requirement-enforced", "REQ-R");
    let decision = ("decision-enforced", "ADR-D");
    let structural_req = ("structural-enforcement", "REQ-R");
    let structural_adr = ("structural-enforcement", "ADR-D");
    for (enforcement, relation, expected) in [
        ("behavioral", "implements", &[requirement, decision][..]),
        ("behavioral", "verifies", &[]),
        ("behavioral", "enforces", &[]),
        (
            "structural",
            "implements",
            &[requirement, structural_req, structural_adr],
        ),
        ("structural", "verifies", &[structural_req, structural_adr]),
        ("structural", "enforces", &[]),
    ] {
        project.write(&[
            accepted("GOAL-G"),
            accepted("REQ-R")
                .link("Contributes to", "GOAL-G")
                .field("Enforcement", enforcement),
            accepted("ADR-D").field("Enforcement", enforcement),
            accepted("ADR-PURE"),
        ]);
        project.code(&[(
            "src/lib.rs",
            format!("// @mara {relation} REQ-R\n// @mara {relation} ADR-D\n"),
        )]);
        assert_eq!(
            project.validate(),
            expected
                .iter()
                .map(|&(code, id)| (code.to_owned(), id.to_owned()))
                .collect(),
            "{enforcement} {relation}"
        );
        let gaps = project.rows("view", "verification-gaps", &["--input", "path=src"]);
        if expected.is_empty() {
            assert!(gaps.is_empty(), "{gaps:?}");
        } else {
            assert_eq!(
                gaps,
                rows(&[
                    ["REQ-R", "REQ-R", enforcement, "missing"],
                    ["ADR-D", "ADR-D", enforcement, "missing"],
                ])
            );
        }
    }
}

// @mara verifies REQ-LEAN-VERIFICATION-GAPS
// @mara verifies REQ-LEAN-ENFORCEMENT
#[test]
fn only_an_accepted_gap_and_a_distinct_accepting_decision_waive_the_exact_subject() {
    let mut project = Project::from_template("lean");
    project.code(&[("src/lib.rs", markers(&["implements REQ-R"]))]);
    let paths = ["--input", "path=src/lib.rs"];
    let goal = accepted("GOAL-G");
    let requirement = accepted("REQ-R")
        .link("Contributes to", "GOAL-G")
        .field("Enforcement", "structural");
    let gap = accepted("RISK-K").field("Kind", "verification-gap");
    let risk = gap.clone().link("Threatens", "REQ-R");
    let waiver = accepted("ADR-W").link("Accepts", "RISK-K");
    let missing = BTreeSet::from([
        ("requirement-enforced".to_owned(), "REQ-R".to_owned()),
        ("structural-enforcement".to_owned(), "REQ-R".to_owned()),
    ]);
    let mut draft_risk = missing.clone();
    draft_risk.insert(("links-to-accepted".to_owned(), "ADR-W".to_owned()));
    for (risk, decision, expected) in [
        (risk.clone(), waiver.clone(), BTreeSet::new()),
        (risk.clone(), waiver.as_draft(), missing.clone()),
        (risk.clone(), accepted("ADR-W"), missing.clone()),
        (risk.as_draft(), waiver.clone(), draft_risk),
        (
            accepted("RISK-K")
                .field("Kind", "operational")
                .link("Threatens", "REQ-R"),
            waiver.clone(),
            missing.clone(),
        ),
        (
            gap.clone().link("Threatens", "GOAL-G"),
            waiver.clone(),
            missing,
        ),
    ] {
        project.write(&[goal.clone(), requirement.clone(), risk, decision]);
        assert_eq!(project.validate(), expected);
        let gaps = project.rows("view", "verification-gaps", &paths);
        if expected.is_empty() {
            assert!(gaps.is_empty(), "{gaps:?}");
        } else {
            assert_eq!(gaps, rows(&[["REQ-R", "REQ-R", "structural", "missing"]]));
        }
    }
    project.code(&[("src/lib.rs", markers(&["implements REQ-OTHER"]))]);
    project.write(&[
        goal,
        requirement,
        accepted("REQ-OTHER").link("Contributes to", "GOAL-G"),
        risk,
        waiver.clone(),
    ]);
    assert_eq!(
        project.validate(),
        BTreeSet::from([("requirement-enforced".into(), "REQ-OTHER".into())])
    );
    assert_eq!(
        project.rows("view", "verification-gaps", &paths),
        rows(&[["REQ-OTHER", "REQ-OTHER", "any", "missing"]])
    );
    let map = project.rows("view", "enforcement-map", &["--id", "REQ-R"]);
    assert_eq!(
        map,
        rows(&[[
            "REQ-R",
            "REQ-R",
            "requirement",
            "accepted",
            "structural",
            "risk-accepted",
            "0",
            "0",
            "0",
            "yes"
        ]])
    );
    let subject = accepted("ADR-D").field("Enforcement", "behavioral");
    let risk = gap.link("Threatens", "ADR-D");
    project.code(&[("src/lib.rs", markers(&["implements ADR-D"]))]);
    project.write(&[risk.clone(), subject.clone().link("Accepts", "RISK-K")]);
    assert_eq!(
        project.validate(),
        BTreeSet::from([("decision-enforced".into(), "ADR-D".into())])
    );
    assert_eq!(
        project.rows("view", "verification-gaps", &paths),
        rows(&[["ADR-D", "ADR-D", "behavioral", "missing"]])
    );
    project.write(&[risk, subject, waiver]);
    assert!(project.validate().is_empty());
    assert!(project.rows("view", "verification-gaps", &paths).is_empty());
}

// @mara verifies REQ-LEAN-CHANGE-IMPACT
#[test]
fn affected_tests_keep_each_contract_once_per_file_across_the_batch() {
    let mut project = Project::from_template("lean");
    project.write(&[
        accepted("GOAL-AUTH"),
        accepted("REQ-LOGIN").link("Contributes to", "GOAL-AUTH"),
        accepted("ADR-RESET").field("Enforcement", "behavioral"),
        draft("REQ-PLAN"),
        retired("REQ-OLD"),
        accepted("REQ-OTHER").link("Contributes to", "GOAL-AUTH"),
    ]);
    project.code(&[
        (
            "src/auth/login.rs",
            markers(&["implements REQ-LOGIN", "implements REQ-OLD"]),
        ),
        (
            "src/reset.rs",
            markers(&["enforces ADR-RESET", "implements REQ-PLAN"]),
        ),
        ("src/authz.rs", markers(&["implements REQ-OTHER"])),
        (
            "src/shared.rs",
            markers(&[
                "verifies REQ-LOGIN",
                "verifies REQ-LOGIN",
                "verifies ADR-RESET",
                "verifies REQ-OLD",
                "verifies REQ-OTHER",
            ]),
        ),
        (
            "src/more.rs",
            markers(&["verifies REQ-LOGIN", "verifies REQ-PLAN"]),
        ),
    ]);
    let login = [
        ["REQ-LOGIN", "REQ-LOGIN", "src/shared.rs"],
        ["REQ-LOGIN", "REQ-LOGIN", "src/more.rs"],
    ];
    for path in ["src/auth", "src/auth/", "././src/auth/login.rs"] {
        assert_eq!(
            project.rows(
                "view",
                "affected-tests",
                &["--input", &format!("path={path}")]
            ),
            rows(&login)
        );
    }
    let batch = project.input(
        "path",
        &serde_json::json!([
            ["./src/auth/"],
            ["src/auth/login.rs"],
            ["src/reset.rs"],
            ["src/reset.rs"]
        ]),
    );
    // Beside the nested rows, which `Project::input` keeps in `path.json`.
    let file = project.root().join("flat.json");
    let paths = [
        "./src/auth/",
        "src/auth/login.rs",
        "src/reset.rs",
        "src/reset.rs",
    ];
    fs::write(&file, serde_json::json!(paths).to_string()).unwrap();
    let flat = format!("path=@{}", file.display());
    let reset = ["ADR-RESET", "ADR-RESET", "src/shared.rs"];
    let result = project.mara(&["query", "view", "affected-tests", "--input", &batch]);
    assert_eq!(result.status, 0, "{result:#?}");
    assert_eq!(result.json["rows"].as_array().unwrap().len(), 4);
    let file = project.root().join("affected-tests.json");
    let output = format!("--output={}", file.display());
    let saved = project.mara(&[
        "query",
        "view",
        "affected-tests",
        "--input",
        &batch,
        &output,
    ]);
    assert_eq!(saved.status, 0, "{saved:#?}");
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
    let paged = result.json["rows"].as_array().unwrap().iter();
    assert_eq!(
        saved,
        paged
            .map(|row| row["values"].clone())
            .collect::<serde_json::Value>()
    );
    assert_eq!(
        project.rows("view", "affected-tests", &["--input", &batch]),
        rows(&[
            login[0],
            login[1],
            reset,
            ["REQ-PLAN", "REQ-PLAN", "src/more.rs"]
        ])
    );
    let from_flat = project.mara(&["query", "view", "affected-tests", "--input", &flat]);
    assert_eq!(from_flat.status, 0, "{from_flat:#?}");
    assert_eq!(from_flat.json, result.json);
    assert_eq!(
        project.rows(
            "view",
            "affected-tests",
            &["--input", &batch, "--id", "REQ-LOGIN", "--id", "ADR-RESET"]
        ),
        rows(&[login[0], login[1], reset])
    );
}

// @mara verifies REQ-LEAN-CHANGE-IMPACT
#[test]
fn checks_include_touched_files_but_other_implementations_exclude_the_whole_batch() {
    let mut project = Project::from_template("lean");
    project.write(&[
        accepted("GOAL-G"),
        accepted("REQ-R").link("Contributes to", "GOAL-G"),
        accepted("ADR-D"),
    ]);
    project.code(&[
        ("src/a.rs", markers(&["verifies REQ-R", "implements ADR-D"])),
        (
            "src/b/lib.rs",
            markers(&["implements REQ-R", "enforces ADR-D"]),
        ),
        (
            "src/check.rs",
            markers(&["enforces REQ-R", "enforces REQ-R", "enforces ADR-D"]),
        ),
        (
            "src/other.rs",
            markers(&["implements REQ-R", "implements ADR-D", "implements REQ-R"]),
        ),
    ]);
    assert!(project.validate().is_empty());
    let batch = project.input("path", &serde_json::json!([["src/a.rs"], ["./src/b/"]]));
    let paths = ["--input", &batch];
    assert_eq!(
        project.rows("execute", "enforcement-links", &["--id", "REQ-R"]),
        rows(&[
            ["REQ-R", "REQ-R", "verifies", "src/a.rs", "1", ""],
            ["REQ-R", "REQ-R", "implements", "src/b/lib.rs", "1", ""],
            ["REQ-R", "REQ-R", "enforces", "src/check.rs", "1", ""],
            ["REQ-R", "REQ-R", "enforces", "src/check.rs", "2", ""],
            ["REQ-R", "REQ-R", "implements", "src/other.rs", "1", ""],
            ["REQ-R", "REQ-R", "implements", "src/other.rs", "3", ""],
        ])
    );
    assert_eq!(
        project.rows("view", "affected-enforcement", &paths),
        rows(&[
            ["REQ-R", "REQ-R", "src/check.rs"],
            ["ADR-D", "ADR-D", "src/check.rs"],
            ["ADR-D", "ADR-D", "src/b/lib.rs"],
        ])
    );
    assert_eq!(
        project.rows("view", "change-impact", &paths),
        rows(&[
            ["REQ-R", "REQ-R", "src/other.rs", "1", ""],
            ["ADR-D", "ADR-D", "src/other.rs", "2", ""],
            ["REQ-R", "REQ-R", "src/other.rs", "3", ""],
        ])
    );
    assert_eq!(
        project.rows("view", "affected-tests", &["--input", "path=."]),
        rows(&[["REQ-R", "REQ-R", "src/a.rs"]])
    );
    assert!(
        project
            .rows("view", "change-impact", &["--input", "path=./"])
            .is_empty()
    );
    let empty = project.input("path", &serde_json::json!([]));
    for name in [
        "affected-tests",
        "affected-enforcement",
        "affected-risks",
        "change-impact",
        "verification-gaps",
    ] {
        for input in ["path=src/unrelated", &empty] {
            assert!(
                project.rows("view", name, &["--input", input]).is_empty(),
                "{name} {input}"
            );
        }
    }
}

// @mara verifies REQ-LEAN-AFFECTED-RISKS
#[test]
fn risks_follow_grounding_through_ancestors_decisions_and_mitigations() {
    let mut project = Project::from_template("lean");
    project.write(&[
        accepted("GOAL-G"),
        accepted("REQ-PARENT").link("Contributes to", "GOAL-G"),
        accepted("REQ-CHILD")
            .link("Decomposes", "REQ-PARENT")
            .link("Mitigates", "RISK-LINK"),
        accepted("ADR-POLICY").link("Justifies", "REQ-PARENT"),
        accepted("RISK-PARENT").link("Threatens", "REQ-PARENT"),
        accepted("RISK-GOAL").link("Threatens", "GOAL-G"),
        accepted("RISK-POLICY").link("Threatens", "ADR-POLICY"),
        accepted("ADR-W").link("Accepts", "RISK-POLICY"),
        draft("RISK-W").link("Threatens", "ADR-W"),
        accepted("RISK-LINK").link("Threatens", "REQ-RELATED"),
        accepted("REQ-RELATED").link("Contributes to", "GOAL-G"),
        accepted("RISK-RELATED").link("Threatens", "REQ-RELATED"),
        retired("RISK-OLD").link("Threatens", "REQ-CHILD"),
        draft("REQ-OTHER"),
        draft("RISK-OTHER").link("Threatens", "REQ-OTHER"),
    ]);
    project.code(&[
        (
            "src/lib.rs",
            markers(&["implements REQ-CHILD", "implements ADR-POLICY"]),
        ),
        (
            "src/check.rs",
            markers(&["verifies REQ-PARENT", "verifies REQ-RELATED"]),
        ),
    ]);
    let risk = |id, status, detail| ["REQ-CHILD", "REQ-CHILD", id, status, detail];
    assert_eq!(
        project.rows(
            "view",
            "affected-risks",
            &["--input", "path=src/lib.rs", "--id", "REQ-CHILD"]
        ),
        rows(&[
            risk(
                "RISK-PARENT",
                "accepted",
                "threatens:REQ-PARENT (no-accepting-adr)"
            ),
            risk(
                "RISK-GOAL",
                "accepted",
                "threatens:GOAL-G (no-accepting-adr)"
            ),
            risk(
                "RISK-POLICY",
                "accepted",
                "threatens:ADR-POLICY (accepted-by:ADR-W)"
            ),
            risk("RISK-W", "draft", "threatens:ADR-W (no-accepting-adr)"),
            risk(
                "RISK-LINK",
                "accepted",
                "threatens:REQ-RELATED (no-accepting-adr)"
            ),
            risk(
                "RISK-RELATED",
                "accepted",
                "threatens:REQ-RELATED (no-accepting-adr)"
            ),
        ])
    );
    assert!(
        project
            .rows("view", "affected-tests", &["--input", "path=src/lib.rs"])
            .is_empty()
    );
}

// @mara verifies REQ-LEAN-VERIFICATION-GAPS
#[test]
fn incomplete_scans_leave_only_unresolved_obligations_unavailable() {
    let mut project = Project::from_template("lean");
    project.write(&[
        accepted("GOAL-G"),
        accepted("REQ-R").link("Contributes to", "GOAL-G"),
        accepted("ADR-TYPE").field("Enforcement", "structural"),
        accepted("ADR-WAIVED").field("Enforcement", "structural"),
        accepted("RISK-GAP")
            .field("Kind", "verification-gap")
            .link("Threatens", "ADR-WAIVED"),
        accepted("ADR-W").link("Accepts", "RISK-GAP"),
        accepted("ADR-CHECKED").field("Enforcement", "structural"),
        draft("REQ-PLAN"),
        retired("REQ-OLD"),
    ]);
    project.code(&[
        (
            "src/lib.rs",
            markers(&[
                "implements REQ-R",
                "verifies ADR-TYPE",
                "verifies ADR-WAIVED",
                "implements ADR-W",
                "enforces ADR-CHECKED",
                "implements REQ-PLAN",
                "implements REQ-OLD",
            ]),
        ),
        ("src/hidden.rs", markers(&["enforces ADR-TYPE"])),
    ]);
    let paths = ["--input", "path=src/lib.rs"];
    let hidden = project.path().join("src/hidden.rs");
    fs::set_permissions(&hidden, fs::Permissions::from_mode(0o000)).unwrap();
    let gaps = project.rows("view", "verification-gaps", &paths);
    fs::set_permissions(&hidden, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(
        gaps,
        rows(&[
            ["REQ-R", "REQ-R", "any", "unavailable"],
            ["ADR-TYPE", "ADR-TYPE", "structural", "unavailable"],
        ])
    );
    assert_eq!(
        project.rows("view", "verification-gaps", &paths),
        rows(&[["REQ-R", "REQ-R", "any", "missing"]])
    );
}
