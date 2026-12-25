//! `item create` at each position, with an ID given or proposed.

use mara_engine::document::is_mid;

use crate::{Project, document, item, line_of, mid};

/// `item create` of a requirement into `path` with every part a request supplies, then
/// `extra`.
fn create<'a>(path: &'a str, title: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec![
        "item",
        "create",
        "requirement",
        path,
        "--title",
        title,
        "--field",
        "status=accepted",
        "--field",
        "priority=high",
        "--body",
        "The system *shall* do it.",
    ];
    args.extend(extra);
    args
}

fn two_items() -> String {
    document(
        "Requirements",
        &[
            item(&mid(1), "Requirement", "REQ-ONE", "One", &[], "First."),
            item(&mid(2), "Requirement", "REQ-TWO", "Two", &[], "Second."),
        ],
    ) + "\n---\n\nClosing narrative.\n"
}

// @mara verifies REQ-CREATE-ITEM
#[test]
fn creates_a_complete_item_that_get_returns() {
    let project = Project::new();
    project.write("docs/reqs.mara.md", &two_items());
    let mut mids = vec![mid(1), mid(2)];
    for id in [Some("REQ-GIVEN"), None] {
        let mut extra = vec![];
        if let Some(id) = id {
            extra.extend(["--id", id]);
        }
        let title = match id {
            Some(_) => "Given an ID",
            None => "Phishing-resistant auth",
        };
        let run = project
            .run(&create("docs/reqs.mara.md", title, &extra))
            .ok();
        let created = &run.json()["item"];
        let expected = id.unwrap_or("REQ-PHISHING-RESISTANT-AUTH");
        assert_eq!(created["id"], expected, "{run:#?}");
        assert_eq!(created["type"], "requirement");
        assert_eq!(created["title"], title);
        let assigned = created["mid"].as_str().unwrap();
        assert!(is_mid(assigned), "{assigned}");
        assert!(!mids.iter().any(|mid| mid == assigned), "{assigned}");
        mids.push(assigned.to_owned());
        let got = project.run(&["get", expected]).ok().json();
        assert_eq!(got["node"]["mid"], created["mid"]);
        assert_eq!(got["node"]["line"], created["line"]);
        let rows: Vec<(&str, &str)> = got["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                let text = |key: &str| row[key].as_str().unwrap();
                (text("key"), text("value"))
            })
            .collect();
        assert_eq!(
            rows,
            [
                ("Type", "Requirement"),
                ("ID", expected),
                ("Status", "Accepted"),
                ("Priority", "High")
            ]
        );
        assert!(
            got["content"]
                .as_str()
                .unwrap()
                .contains("The system *shall* do it.")
        );
    }
    project.valid();
}

#[test]
fn ends_the_document_without_a_position() {
    let project = Project::new();
    let before = two_items();
    project.write("docs/reqs.mara.md", &before);
    let run = project.run(&create("docs/reqs.mara.md", "Last", &[])).ok();
    let after = project.read("docs/reqs.mara.md");
    let created = &run.json()["item"];
    let mid = created["mid"].as_str().unwrap();
    let expected = format!(
        "{before}\n---\n\n<a id=\"{mid}\"></a>\n\n## Last\n\n| Type | Requirement |\n| --- | --- |\n\
         | ID | REQ-LAST |\n| Status | Accepted |\n| Priority | High |\n\nThe system *shall* do it.\n"
    );
    assert_eq!(after, expected);
    let anchor = format!("<a id=\"{mid}\"></a>");
    assert_eq!(created["line"], line_of(&after, &anchor) as u64);
    project.valid();
}

// @mara verifies REQ-CREATE-ITEM
#[test]
fn starts_at_the_line_given_and_merges_with_no_neighbour() {
    let before = two_items();
    let separator = before
        .lines()
        .enumerate()
        .filter(|(_, line)| *line == "---")
        .nth(1)
        .map(|(index, _)| index + 1)
        .unwrap();
    let narrative = line_of(&before, "Closing narrative.");
    let anchor = line_of(&before, &format!("<a id=\"{}\"", mid(2)));
    for line in [1, narrative, separator, anchor] {
        let project = Project::new();
        project.write("docs/reqs.mara.md", &before);
        let at = line.to_string();
        let run = project
            .run(&create("docs/reqs.mara.md", "Inserted", &["--line", &at]))
            .ok();
        let after = project.read("docs/reqs.mara.md");
        let created = &run.json()["item"];
        let mid = created["mid"].as_str().unwrap();
        // What was before the line stays before the item, and what was at the line follows it.
        let start: usize = before.lines().take(line - 1).map(|l| l.len() + 1).sum();
        let (head, tail) = before.split_at(start);
        assert!(after.starts_with(head), "line {line}: {after}");
        assert!(after.ends_with(tail), "line {line}: {after}");
        let rest = &after[head.len()..];
        let anchor = format!("<a id=\"{mid}\"></a>");
        // The item starts at the line, after the separator that it needs there when none comes
        // before the line.
        let anchor_line = match rest.starts_with(&anchor) {
            true => line,
            false => {
                assert!(
                    rest.starts_with(&format!("---\n\n{anchor}")),
                    "line {line}: {rest:?}"
                );
                line + 2
            }
        };
        let expected = if line == separator { line + 2 } else { line };
        assert_eq!(anchor_line, expected, "line {line}");
        assert_eq!(created["line"], anchor_line as u64, "line {line}");
        assert_eq!(line_of(&after, &anchor), anchor_line);
        // Each neighbour is still its own region with its own body.
        for (id, body) in [
            ("REQ-ONE", "First."),
            ("REQ-TWO", "Second."),
            ("REQ-INSERTED", "The system *shall* do it."),
        ] {
            let got = project.run(&["get", id]).ok().json();
            assert_eq!(got["content"], body, "{id} after a create at line {line}");
        }
        assert_eq!(
            project.run(&["item", "list"]).ok().json()["items"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        project.valid();
    }
}

#[test]
fn refuses_a_line_inside_an_item_or_past_the_end() {
    let project = Project::new();
    let before = two_items();
    project.write("docs/reqs.mara.md", &before);
    let anchor = line_of(&before, "<a id=");
    let body = line_of(&before, "First.");
    let past = before.lines().count() + 2;
    for line in (anchor + 1..=body).chain([past]) {
        let line = line.to_string();
        let tree = project.tree();
        project
            .run(&create("docs/reqs.mara.md", "Nowhere", &["--line", &line]))
            .refused("invalid-position");
        project.unchanged(&tree, &format!("a create at line {line}"));
    }
}

#[test]
fn creates_a_new_document_that_the_patterns_match() {
    let project = Project::new();
    project.write("docs/reqs.mara.md", &two_items());
    let run = project
        .run(&create(
            "docs/new/area/first.mara.md",
            "First of its file",
            &[],
        ))
        .ok();
    let created = project.read("docs/new/area/first.mara.md");
    assert!(created.starts_with("<a id=\""), "{created}");
    assert_eq!(run.json()["item"]["line"], 1);
    assert_eq!(run.json()["files"][0], "docs/new/area/first.mara.md");
    project.run(&["get", "REQ-FIRST-OF-ITS-FILE"]).ok();
    project.valid();
}

#[test]
fn refuses_a_new_document_that_would_be_no_input() {
    let project = Project::new();
    project.write("docs/reqs.mara.md", &two_items());
    project.write(".gitignore", "docs/ignored/\ndocs/skipped.mara.md\n");
    for path in [
        "notes/outside.mara.md",
        "docs/plain.md",
        "docs/ignored/new.mara.md",
        "docs/skipped.mara.md",
    ] {
        let tree = project.tree();
        project
            .run(&create(path, "Nowhere", &[]))
            .refused("not-an-input");
        project.unchanged(&tree, path);
    }
}

#[test]
fn rejects_a_mid_option() {
    let project = Project::new();
    project.write("docs/reqs.mara.md", &two_items());
    let tree = project.tree();
    let unused = mid(9);
    project
        .run(&create(
            "docs/reqs.mara.md",
            "With a MID",
            &["--mid", &unused],
        ))
        .rejected();
    project.unchanged(&tree, "a create with a MID");
}

#[test]
fn refuses_what_the_schema_or_the_identity_rules_do_not_allow() {
    let project = Project::new();
    project.write("docs/reqs.mara.md", &two_items());
    let tree = project.tree();
    let base = |kind: &'static str, title: &'static str| {
        vec![
            "item",
            "create",
            kind,
            "docs/reqs.mara.md",
            "--title",
            title,
            "--body",
            "Text.",
        ]
    };
    // The ID proposed from the title is that of another item: the refusal says how to give one.
    let mut args = base("requirement", "One");
    args.extend(["--field", "status=draft"]);
    let run = project.run(&args).refused("invalid-item");
    for part in ["ID `REQ-ONE` is already the ID of", "give one with `--id`"] {
        assert!(run.message().contains(part), "no {part:?} in {run:#?}");
    }
    project.unchanged(&tree, &format!("{args:?}"));
    // Each request with the title of an item, and with one that proposes an ID that no item has:
    // then the request has only the named fault.
    for (extra, code, kind, fault) in [
        (
            vec!["--field", "status=draft", "--id", "REQ-ONE"],
            "invalid-item",
            "requirement",
            "ID `REQ-ONE` is already the ID of",
        ),
        (
            vec!["--field", "status=draft", "--id", "NEED-X"],
            "invalid-item",
            "requirement",
            "`NEED-X` does not start with `REQ-`",
        ),
        (
            vec!["--field", "status=draft", "--id", "req-lower"],
            "invalid-item",
            "requirement",
            "`req-lower` is not an ID",
        ),
        (
            vec!["--field", "status=draft", "--id", "REQ-lower"],
            "invalid-item",
            "requirement",
            "`REQ-lower` is not an ID",
        ),
        (
            vec!["--field", "status=done"],
            "invalid-item",
            "requirement",
            "`done` is not a status of the schema",
        ),
        (
            vec!["--field", "status=draft", "--field", "priority=urgent"],
            "invalid-item",
            "requirement",
            "`urgent` is not a value of `Priority`",
        ),
        (
            vec![
                "--field",
                "status=draft",
                "--field",
                "priority=high",
                "--field",
                "priority=low",
            ],
            "invalid-item",
            "requirement",
            "`Priority` takes one value",
        ),
        (
            vec!["--field", "status=draft", "--field", "colour=red"],
            "invalid-item",
            "requirement",
            "type `requirement` declares no field `colour`",
        ),
        (
            vec!["--field", "status=draft", "--field", "satisfies=NEED-X"],
            "invalid-item",
            "requirement",
            "`Satisfies` is a relation",
        ),
        (vec![], "invalid-item", "requirement", "needs `Status`"),
        (
            vec!["--field", "status=draft"],
            "invalid-item",
            "design",
            "needs `Rationale`",
        ),
        (
            vec!["--field", "status=draft"],
            "unknown-declaration",
            "risk",
            "the schema declares no type `risk`",
        ),
    ] {
        for title in ["One", "Unused"] {
            let mut args = base(kind, title);
            args.extend(extra.iter().copied());
            let run = project.run(&args).refused(code);
            assert!(
                title == "One" || run.message().contains(fault),
                "no {fault:?} in {run:#?}"
            );
            project.unchanged(&tree, &format!("{args:?}"));
        }
    }
    // A title the writer cannot write, a missing title or body, and a key that is no field.
    for args in [
        vec![
            "item",
            "create",
            "requirement",
            "docs/reqs.mara.md",
            "--title",
            " x",
            "--body",
            "B.",
        ],
        vec![
            "item",
            "create",
            "requirement",
            "docs/reqs.mara.md",
            "--body",
            "B.",
        ],
        vec![
            "item",
            "create",
            "requirement",
            "docs/reqs.mara.md",
            "--title",
            "T",
        ],
        vec![
            "item",
            "create",
            "requirement",
            "docs/reqs.mara.md",
            "--title",
            "T",
            "--body",
            "B.",
            "--field",
            "type=need",
        ],
        vec![
            "item",
            "create",
            "requirement",
            "../outside.mara.md",
            "--title",
            "T",
            "--body",
            "B.",
        ],
    ] {
        project.run(&args).rejected();
        project.unchanged(&tree, &format!("{args:?}"));
    }
}
