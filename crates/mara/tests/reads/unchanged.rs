//! Read-only checks for the read operations: on a broken project, no read, failing ones included,
//! creates, deletes or modifies a file.

use std::fs;

use crate::{Project, item, link, mid};

#[path = "../support/entries.rs"]
mod entries;

use entries::tree;

#[test]
fn the_tree_tells_a_directory_an_empty_file_and_a_link_to_one_apart() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("directory")).unwrap();
    fs::write(dir.path().join("file"), "").unwrap();
    std::os::unix::fs::symlink("file", dir.path().join("link")).unwrap();
    let tree = tree(dir.path());
    let entry = |name: &str| {
        let (kind, bytes, _) = &tree[name];
        (kind, bytes)
    };
    assert_ne!(entry("directory"), entry("file"));
    assert_ne!(entry("file"), entry("link"));
    assert_ne!(entry("link"), entry("directory"));
}

// @mara verifies REQ-READS-NEVER-WRITE
#[test]
fn no_read_changes_a_file_of_a_broken_project() {
    let project = Project::new();
    // A missing anchor, a bare-ID relation value, stale link paths and text, invalid rows.
    let missing_anchor =
        "### No anchor\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-NONE |\n\nBody.\n";
    let broken = item(
        &mid(1),
        "Requirement",
        "REQ-BROKEN",
        "Broken",
        &[
            ("Satisfies", "NEED-BARE"),
            ("Refines", &link("REQ-OLD-NAME", "wrong.mara.md", &mid(2))),
            ("Colour", "Red"),
            ("Priority", "Urgent"),
            ("Priority", "Urgent"),
        ],
        &format!("Mentions {}.", link("gone", "elsewhere.mara.md", &mid(9))),
    );
    let target = item(
        &mid(2),
        "Requirement",
        "REQ-TARGET",
        "Target",
        &[],
        "Holds word.",
    );
    let text = format!(
        "# Broken\n\nNarrative word.\n\n---\n\n{missing_anchor}\n---\n\n{broken}\n---\n\n{target}"
    )
    .replace('\n', "\r\n");
    project.write("docs/a.mara.md", &text);
    let before = tree(&project.root());
    let page = project
        .run(&["item", "list", "--limit", "1", "--format", "json"])
        .ok()
        .json();
    let cursor = page["next_cursor"].as_str().unwrap().to_owned();
    assert!(
        tree(&project.root()) == before,
        "the first read changed the project tree"
    );
    // Each read with its exit status.
    let reads: Vec<(Vec<&str>, i32)> = vec![
        (vec!["search", "word"], 0),
        (vec!["search", "word", "--format", "json"], 0),
        (vec!["get", "REQ-BROKEN"], 0),
        (vec!["get", "docs/a.mara.md:3", "--format", "json"], 0),
        (vec!["get", "docs/a.mara.md"], 0),
        (vec!["relation", "list", "REQ-BROKEN"], 0),
        (vec!["relation", "list", "docs/a.mara.md"], 0),
        (vec!["item", "list", "--cursor", &cursor], 0),
        (vec!["schema", "list"], 0),
        (vec!["schema", "get", "requirement"], 0),
        // Requests that fail, then requests that are rejected.
        (vec!["get", "REQ-MISSING"], 1),
        (
            vec!["item", "list", "--type", "requirement", "--cursor", &cursor],
            1,
        ),
        (vec!["schema", "get", "missing"], 1),
        (vec!["search", "word", "--limit", "0"], 2),
        (vec!["item", "list", "--no-such-option"], 2),
    ];
    for (read, status) in reads {
        project.run(&read).status(status);
        assert!(
            tree(&project.root()) == before,
            "{read:?} changed the project tree"
        );
    }
}
