//! Move items across directories and check identities, relative links and project boundaries.

use serde_json::{Value, json};

use crate::{Project, X, Y, Z, item, unchanged};

/// The connections of `relation list`: kind, relation, direction and neighbour.
fn connections(project: &Project, node: &str) -> Vec<Value> {
    let result = project.json(&["relation", "list", node], 0);
    let mut connections: Vec<Value> = result["connections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|connection| {
            json!({
                "kind": connection["kind"],
                "relation": connection["relation"],
                "direction": connection["direction"],
                "neighbour": connection["neighbour"]["mid"],
            })
        })
        .collect();
    connections.sort_by_key(|connection| connection.to_string());
    connections
}

// @mara verifies REQ-MOVE-ITEM
// @mara verifies REQ-STABLE-IDENTITY
#[test]
fn moves_an_item_to_a_document_in_another_directory_with_every_link() {
    let project = Project::three_directories();
    assert_eq!(project.problems(), []);
    let before = connections(&project, X);
    let rows = project.json(&["get", X], 0)["rows"]
        .as_array()
        .unwrap()
        .len();

    let result = project.json(&["item", "move", "REQ-MOVED", "two/b.mara.md"], 0);
    assert_eq!(result["item"]["path"], "two/b.mara.md");
    assert_eq!(result["item"]["mid"], X);
    assert_eq!(result["from"], json!({"path": "one/a.mara.md", "line": 5}));
    // Destination, source, then the other document whose links change.
    assert_eq!(
        result["files"],
        json!(["two/b.mara.md", "one/a.mara.md", "three/c.mara.md"])
    );
    assert_eq!(project.problems(), []);

    // The anchor, heading, rows and body, with the item's own links resolving from the new file.
    let moved = item(
        X,
        "REQ-MOVED",
        &format!(
            "| Refines | [REQ-NEIGHBOUR](../one/a.mara.md#{Y}) |\n\
             | Refines | [REQ-THIRD](../three/c.mara.md#{Z}) |\n"
        ),
        &format!(
            "It mentions [itself](#{X}), [REQ-NEIGHBOUR](../one/a.mara.md#{Y}) and [the third](../three/c.mara.md#{Z}).\n\n"
        ),
    );
    let destination = project.read("two/b.mara.md");
    assert!(
        destination.ends_with(&format!("\n---\n\n{moved}")),
        "{destination}"
    );
    // Every inbound relation link and mention carries the new path.
    assert!(destination.contains(&format!("| Refines | [REQ-MOVED](#{X}) |")));
    assert!(destination.contains(&format!("[the moved item](#{X})")));
    let source = project.read("one/a.mara.md");
    assert!(!source.contains(&format!("<a id=\"{X}\">")));
    assert!(source.contains(&format!("| Refines | [REQ-MOVED](../two/b.mara.md#{X}) |")));
    assert!(source.contains(&format!("It mentions [REQ-MOVED](../two/b.mara.md#{X}).")));
    let third = project.read("three/c.mara.md");
    assert_eq!(
        third.matches(&format!("](../two/b.mara.md#{X})")).count(),
        3
    );

    // `get` and `relation list` of the MID: the item at its new location, every connection.
    let got = project.json(&["get", X], 0);
    assert_eq!(got["node"]["path"], "two/b.mara.md");
    assert_eq!(got["rows"].as_array().unwrap().len(), rows);
    assert_eq!(connections(&project, X), before);
    // No document that the move wrote starts with `---`.
    for path in ["one/a.mara.md", "two/b.mara.md", "three/c.mara.md"] {
        assert!(!project.read(path).starts_with("---"), "{path}");
    }
}

// @mara verifies REQ-MOVE-ITEM
// @mara verifies REQ-STABLE-IDENTITY
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn moves_only_paths_before_queries() {
    let project = Project::new();
    let source = "q?mark.mara.md";
    let destination = "sub/other.mara.md";
    let moved = item(
        X,
        "REQ-MOVED",
        &format!("| Refines | [REQ-Y](?raw=1#{Y} \"Detail\") |\n"),
        &format!(
            "[Self](?q#{X}) and [one][out] and [two][out].\n\n\
             [out]: <?v=%3F#{Y}> 'Shared'\n\n"
        ),
    );
    let neighbour = item(Y, "REQ-Y", "", &format!("[Here](?q#{X})\n\n"));
    let inbound = format!(
        "[Inline](q%3fmark.mara.md?raw=1#{X} \"Detail\") and [one][r] and [two][r].\n\n\
         [r]: q%3fmark.mara.md?raw=1#{X} \"Shared\"\n"
    );
    project.write(source, &format!("{moved}\n---\n\n{neighbour}"));
    project.write("b.mara.md", &inbound);
    assert_eq!(project.problems(), []);
    let before = connections(&project, X);
    project.json(&["item", "move", X, source], 0);
    assert_eq!(project.read(source), format!("{neighbour}\n---\n\n{moved}"));
    assert_eq!(project.read("b.mara.md"), inbound);
    assert_eq!(project.problems(), []);
    project.json(&["item", "move", X, destination], 0);
    assert_eq!(
        project.read(source),
        neighbour.replace("(?", "(sub/other.mara.md?")
    );
    assert_eq!(
        project.read("b.mara.md"),
        inbound.replace("q%3fmark.mara.md", destination)
    );
    assert_eq!(
        project.read(destination),
        moved
            .replace("(?raw", "(../q%3Fmark.mara.md?raw")
            .replace("<?v", "<../q%3Fmark.mara.md?v")
    );
    assert_eq!(project.problems(), []);
    assert_eq!(connections(&project, X), before);
    assert_eq!(project.json(&["project", "fix"], 0)["repairs_total"], 0);
}

#[test]
fn moves_an_item_into_a_new_document_and_within_its_own() {
    let project = Project::three_directories();
    let result = project.json(&["item", "move", X, "four/five/new.mara.md"], 0);
    assert_eq!(result["files"][0], "four/five/new.mara.md");
    let created = project.read("four/five/new.mara.md");
    assert!(
        created.starts_with(&format!("<a id=\"{X}\"></a>\n")),
        "{created}"
    );
    assert_eq!(project.problems(), []);
    assert_eq!(
        project.json(&["get", X], 0)["node"]["path"],
        "four/five/new.mara.md"
    );

    // Within one document: the item at that position, byte-identical, the other regions as
    // they were.
    let project = Project::three_directories();
    let before = project.read("one/a.mara.md");
    let x_text =
        &before[before.find("<a id").unwrap()..before.find("\n---\n\n<a id=\"01M7D8DZ2R").unwrap()];
    let y_text = &before[before.rfind("<a id").unwrap()..];
    let result = project.json(
        &["item", "move", "REQ-MOVED", "one/a.mara.md", "--line", "1"],
        0,
    );
    assert_eq!(result["files"], json!(["one/a.mara.md"]));
    assert_eq!(result["item"]["line"], 1);
    let after = project.read("one/a.mara.md");
    assert_eq!(after, format!("{x_text}\n---\n\n# One\n\n---\n\n{y_text}"));
    assert_eq!(project.problems(), []);

    // To where it is: nothing is written.
    let tree = project.tree();
    for line in ["1", "15", "16", "17"] {
        let result = project.json(&["item", "move", X, "one/a.mara.md", "--line", line], 0);
        assert_eq!(result["files"], json!([]), "line {line}");
    }
    unchanged(&tree, &project.tree(), "a move to where the item is");
}

// @mara verifies REQ-MOVE-ITEM
#[test]
fn moves_before_an_existing_anchor() {
    let moved = item(X, "REQ-MOVED", "", "");
    let moved = moved.trim_end();
    let existing = item(Y, "REQ-EXISTING", "", "").replace('\n', "\r\n");
    for (prefix, line) in [("", "1"), ("# Page\r\n\r\n---\r\n\r\n", "5")] {
        let project = Project::new();
        project.write("a.mara.md", moved);
        project.write("b.mara.md", &format!("{prefix}{existing}"));
        let args = ["item", "move", X, "b.mara.md", "--line", line];
        let result = project.json(&args, 0);
        assert_eq!(result["item"]["mid"], X);
        assert_eq!(
            project.read("b.mara.md"),
            format!("{prefix}{moved}\r\n\r\n---\r\n\r\n{existing}")
        );
        assert_eq!(project.problems(), []);
        let tree = project.tree();
        assert_eq!(project.json(&args, 0)["files"], json!([]));
        unchanged(&tree, &project.tree(), "a repeated move");
    }
}

#[test]
fn refuses_a_destination_that_would_be_no_input_and_writes_nothing() {
    let project = Project::three_directories();
    project.write(".gitignore", "ignored/\n");
    project.write("inner/.mara/config.toml", crate::CONFIG);
    project.write("inner/.mara/schema.toml", crate::SCHEMA);
    project.write("inner/doc.mara.md", "# Inner\n");
    project.write("notes.txt", "Notes.\n");
    std::os::unix::fs::symlink(project.path("two"), project.path("linked")).unwrap();
    let tree = project.tree();
    for (path, line, code, status) in [
        ("notes.md", None, "not-an-input", 1),
        ("ignored/x.mara.md", None, "not-an-input", 1),
        // A path below the inner project's root.
        ("inner/x.mara.md", None, "not-an-input", 1),
        ("inner/doc.mara.md", None, "not-an-input", 1),
        ("linked/x.mara.md", None, "symbolic-link", 1),
        (".git/x.mara.md", None, "not-an-input", 1),
        ("../x.mara.md", None, "invalid-argument", 2),
        ("two/b.mara.md", Some("7"), "invalid-position", 1),
        ("two/b.mara.md", Some("99"), "invalid-position", 1),
        ("two/b.mara.md", Some("0"), "invalid-argument", 2),
    ] {
        let mut args = vec!["item", "move", "REQ-MOVED", path];
        args.extend(line.iter().flat_map(|line| ["--line", line]));
        let result = project.json(&args, status);
        assert_eq!(result["error"]["code"], code, "{path} {line:?}: {result}");
        unchanged(&tree, &project.tree(), path);
    }
}

/// mara-jnvzxr: a relation row and a mention of the moved item that use a definition at the end
/// of the page.
#[test]
fn refuses_a_move_that_would_leave_a_definition_behind() {
    let project = Project::three_directories();
    let text = project.read("one/a.mara.md");
    let text = text.replace(
        &format!("| Refines | [REQ-THIRD](../three/c.mara.md#{Z}) |"),
        "| Refines | [REQ-THIRD][third] |",
    );
    let text = text.replace(
        &format!("[the third](../three/c.mara.md#{Z})"),
        "[the third][third]",
    );
    project.write(
        "one/a.mara.md",
        &format!("{text}\n[third]: ../three/c.mara.md#{Z}\n"),
    );
    assert_eq!(project.problems(), []);
    let tree = project.tree();
    for destination in ["two/b.mara.md", "one/a.mara.md"] {
        let result = project.json(&["item", "move", "REQ-MOVED", destination], 1);
        let error = &result["error"];
        assert_eq!(error["code"], "unreadable-edit", "{result}");
        let message = error["message"].as_str().unwrap();
        assert!(
            message.contains("`[REQ-THIRD][third]`") && message.contains("line 36"),
            "{message}"
        );
        assert_eq!(error["diagnostics"][0]["line"], 14);
        unchanged(&tree, &project.tree(), destination);
    }
    // Moving the item that the definition does not concern works.
    project.json(&["item", "move", "REQ-DEST", "one/a.mara.md"], 0);
    assert_eq!(project.problems(), []);
}

// @mara verifies REQ-MOVE-ITEM
// @mara verifies REQ-MINIMAL-REWRITE
// @mara verifies ADR-LINK-DESTINATION-SPELLING
#[test]
fn rewrites_only_destinations_even_when_labels_and_titles_repeat_them() {
    let project = Project::new();
    let outbound = |prefix: &str| {
        format!(
            "[Read]({prefix}overview.txt) ![example]({prefix}example.svg)\n\n\
         [`x](overview.txt)`]({prefix}overview.txt \"(overview.txt)\")\n\n\
         [other]({prefix}other.mara.md#details 'other.mara.md#details')\n\n\
         [REQ-OTHER]({prefix}other.mara.md#{Y} \"(other.mara.md#{Y})\")\n\n\
         [up]({prefix}../top.txt?raw=1&x=2#here)\n\n\
         [read][file] and [again][file]. ![one][icon] ![two][icon]\n\n\
         [file]: <{prefix}overview.txt> \"overview.txt\"\n\
         [icon]: {prefix}example.svg?v=2#icon 'example.svg'\n\n\
         [external](https://example.org/a#details) ![remote](//cdn.example.org/x)\n\n\
         [absolute](/overview.txt) [mail](mailto:a@example.org) [self](#{X})\n\n"
        )
    };
    let inbound = |path: &str| {
        format!(
            "[REQ-MOVED]({path}#{X} \"(a.mara.md#{X})\")\n\n\
         [`x](a.mara.md#{X})`]({path}#{X} '](a.mara.md#{X})')\n\n"
        )
    };
    let source = item(X, "REQ-MOVED", "", &outbound(""));
    project.write("docs/a.mara.md", &source);
    let other = item(Y, "REQ-OTHER", "", "#### Details\n\n");
    let before = format!(
        "{}[escaped](a\\.mara.md#{X})\n\n---\n\n{other}",
        inbound("a.mara.md")
    );
    project.write("docs/other.mara.md", &before);
    for path in ["docs/overview.txt", "docs/example.svg", "top.txt"] {
        project.write(path, path);
    }
    assert_eq!(project.problems(), []);
    let destination = "docs/sub/c.mara.md";
    let args = ["item", "move", X, destination];
    let result = project.json(&args, 0);
    assert_eq!(
        result["files"],
        json!([destination, "docs/a.mara.md", "docs/other.mara.md"])
    );
    assert_eq!(
        project.read(destination),
        item(X, "REQ-MOVED", "", &outbound("../"))
    );
    assert_eq!(project.read("docs/a.mara.md"), "");
    assert_eq!(
        project.read("docs/other.mara.md"),
        format!(
            "{}[escaped](sub/c.mara.md#{X})\n\n---\n\n{other}",
            inbound("sub/c.mara.md")
        )
    );
    // Each destination that Mara wrote, resolved from the new file's directory, names the file
    // that it named before the move.
    let moved = project.read(destination);
    for (link, target) in [
        ("[Read](", "docs/overview.txt"),
        ("![example](", "docs/example.svg"),
        ("[`x](overview.txt)`](", "docs/overview.txt"),
        ("[other](", "docs/other.mara.md"),
        ("[REQ-OTHER](", "docs/other.mara.md"),
        ("[up](", "top.txt"),
        ("[file]: <", "docs/overview.txt"),
        ("[icon]: ", "docs/example.svg"),
    ] {
        let (_, written) = moved.split_once(link).unwrap();
        let path = written.split(['?', '#', ')', '>', ' ']).next().unwrap();
        let resolved = project.path("docs/sub").join(path).canonicalize();
        assert_eq!(
            resolved.ok(),
            Some(project.path(target).canonicalize().unwrap()),
            "{link}{path}"
        );
    }
    assert_eq!(project.problems(), []);

    // Retry from the state after only the destination reached disk.
    project.write("docs/a.mara.md", &source);
    project.write("docs/other.mara.md", &before);
    let retry = project.json(&args, 0);
    assert_eq!(
        retry["files"],
        json!(["docs/a.mara.md", "docs/other.mara.md"])
    );
    assert_eq!(
        project.read(destination),
        item(X, "REQ-MOVED", "", &outbound("../"))
    );
    assert_eq!(project.problems(), []);
}

// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
// @mara verifies ADR-READ-BACK-EVERY-EDIT
#[test]
fn refuses_uncertain_targets_before_writing_any_file() {
    for body in [
        "[section](#heading)",
        "![image](a&amp;b.svg)",
        "[file][outside]",
        "[file][shared]\n\n[shared]: overview.txt",
    ] {
        let project = Project::new();
        let source = item(X, "REQ-MOVED", "", &format!("{body}\n\n"));
        project.write(
            "docs/a.mara.md",
            &format!("{source}\n[outside]: overview.txt\n"),
        );
        project.write(
            "docs/sub/c.mara.md",
            "# Destination\n\n[shared]: other.txt\n",
        );
        project.write("docs/inbound.mara.md", &format!("[item](a.mara.md#{X})\n"));
        assert_eq!(project.problems(), []);
        let tree = project.tree();
        let result = project.json(&["item", "move", X, "docs/sub/c.mara.md"], 1);
        assert_eq!(
            result["error"]["code"], "unreadable-edit",
            "{body}: {result}"
        );
        unchanged(&tree, &project.tree(), body);
    }
}

// @mara verifies REQ-MOVE-ITEM
#[test]
fn moves_up_a_directory_and_keeps_escaped_query_and_fragment_bytes() {
    let project = Project::new();
    project.write("docs/a(b).svg", "image");
    let source = item(
        X,
        "REQ-MOVED",
        "",
        r#"![icon](../a\(b\).svg\?raw=1\#part "(../a(b).svg)")

[again](../a%28b%29.svg?raw=1#part)

"#,
    );
    project.write("docs/sub/a.mara.md", &source);
    project.json(&["item", "move", X, "docs/b.mara.md"], 0);
    assert_eq!(
        project.read("docs/b.mara.md"),
        source
            .replace(r"../a\(b\).svg", "a%28b%29.svg")
            .replace("../a%", "a%")
    );
    assert_eq!(project.problems(), []);
}

// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
#[test]
fn an_unlocatable_inbound_link_cancels_the_whole_move() {
    let project = Project::new();
    project.write(
        "docs/a.mara.md",
        &item(X, "REQ-MOVED", "", "[read](overview.txt)\n\n"),
    );
    project.write(
        "docs/other.mara.md",
        &format!("[item](a&#46;mara.md#{X} \"(a.mara.md#{X})\")\n"),
    );
    assert_eq!(project.problems(), []);
    let tree = project.tree();
    let result = project.json(&["item", "move", X, "docs/new/c.mara.md"], 1);
    assert_eq!(result["error"]["code"], "unreadable-edit");
    unchanged(&tree, &project.tree(), "ambiguous inbound spelling");
    assert!(!project.path("docs/new").exists());
}

// @mara verifies REQ-MOVE-ITEM
#[test]
fn keeps_explicit_file_links_when_moving_into_the_linked_document() {
    let project = Project::new();
    let body = r#"[Guide](sub/c%28one%29.mara.md "Guide") [Details](sub/c%28one%29.mara.md#details)

[Again][g]

[g]: <sub/c%28one%29.mara.md> "Guide"

"#;
    let original = item(X, "REQ-MOVED", "", body);
    let guide = "## Details\n\nSome text.\n";
    let target = "docs/sub/c(one).mara.md";
    project.write("docs/a.mara.md", &original);
    project.write(target, guide);
    project.json(&["item", "move", X, target], 0);
    assert!(
        project
            .read(target)
            .ends_with(&original.replace("sub/", ""))
    );
    assert_eq!(project.problems(), []);

    // The explicit heading target must still be identifiable on the next move.
    project.json(&["item", "move", X, "docs/b.mara.md"], 0);
    assert_eq!(project.read("docs/b.mara.md"), original);
    assert_eq!(project.problems(), []);
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
#[test]
fn refuses_a_path_edit_that_would_rewrite_html_inside_the_label() {
    let project = Project::new();
    project.write("docs/a.mara.md", &item(X, "REQ-MOVED", "", ""));
    let inbound =
        format!("[<span data=\"](a.mara.md#{X} (\">REQ-MOVED</span>](a.mara.md#{X} (t))\n");
    project.write("docs/other.mara.md", &inbound);
    assert_eq!(project.problems(), []);
    let tree = project.tree();
    let result = project.json(&["item", "move", X, "docs/sub/c.mara.md"], 1);
    assert_eq!(result["error"]["code"], "unreadable-edit");
    unchanged(&tree, &project.tree(), "path in label");
}

// @mara verifies REQ-INTERRUPTED-EDIT-LOSES-NOTHING
#[test]
fn refuses_retry_when_a_definition_shadows_the_moved_items_link() {
    let project = Project::new();
    let source = item(X, "REQ-MOVED", "", "[read][g]\n\n[g]: file.txt\n\n");
    project.write("docs/a.mara.md", &source);
    let target = "docs/sub/c.mara.md";
    project.json(&["item", "move", X, target], 0);
    let moved = project.read(target);
    project.write("docs/a.mara.md", &source);
    project.write(target, &format!("[g]: wrong.txt\n\n{moved}"));
    let tree = project.tree();
    let result = project.json(&["item", "move", X, target], 1);
    assert_eq!(result["error"]["code"], "unreadable-edit");
    unchanged(&tree, &project.tree(), "retry with shadowing definition");
}

// @mara verifies REQ-MOVE-ITEM
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn retargets_mentions_but_leaves_the_same_text_in_plain_fields_alone() {
    let project = Project::new();
    project.write(
        ".mara/schema.toml",
        &format!(
            "{}\n[types.requirement.fields.aliases]\nkind = \"text\"\n",
            crate::SCHEMA
        ),
    );
    let moved = item(X, "REQ-MOVED", "", "");
    let neighbour = item(
        Y,
        "REQ-NEIGHBOUR",
        &format!("| Aliases | [REQ-MOVED](#{X}) |\n"),
        "",
    );
    project.write("a.mara.md", &format!("{moved}\n---\n\n{neighbour}"));
    let third = |path: &str| {
        item(
            Z,
            "REQ-THIRD",
            &format!("| Aliases | [REQ-MOVED](a.mara.md#{X}) |\n"),
            &format!("See [REQ-MOVED]({path}#{X}).\n\n"),
        )
    };
    project.write("b.mara.md", &third("a.mara.md"));
    assert_eq!(project.problems(), []);

    project.json(&["item", "move", X, "sub/c.mara.md"], 0);
    assert_eq!(project.read("a.mara.md"), neighbour);
    assert_eq!(project.read("b.mara.md"), third("sub/c.mara.md"));
    assert_eq!(project.problems(), []);
}
