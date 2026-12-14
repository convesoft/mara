//! Lean rules through the real CLI with Rust comment indexing enabled.

use std::collections::BTreeSet;

use crate::{Project, accepted, rows};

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
    }
}

// @mara verifies REQ-LEAN-ENFORCEMENT
#[test]
fn only_an_accepted_gap_and_a_distinct_accepting_decision_waive_the_exact_subject() {
    let mut project = Project::from_template("lean");
    project.code(&[("src/lib.rs", String::new())]);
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
    }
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
    project.write(&[risk.clone(), subject.clone().link("Accepts", "RISK-K")]);
    assert_eq!(
        project.validate(),
        BTreeSet::from([("decision-enforced".into(), "ADR-D".into())])
    );
    project.write(&[risk, subject, waiver]);
    assert!(project.validate().is_empty());
}
