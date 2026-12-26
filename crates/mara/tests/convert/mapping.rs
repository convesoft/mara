//! A fixture for each row of "Conversion mapping", include patterns with brace alternatives and
//! character classes, items without a status, and values that would become one label.

use crate::{Project, report};

pub const MID_A: &str = "01M7FX0A000000000000000001";
pub const MID_B: &str = "01M7FX0A000000000000000002";
pub const MID_D: &str = "01M7FX0A000000000000000003";

pub const CONFIG: &str = r#"format_version = 3

[project]
name = "fixture"
schema = ".mara/schema.yaml"

[content]
include = ["docs/**/*.mara.md"]

[rules]
format_version = 1
files = [".mara/rules.yaml"]

[[code.languages]]
name = "rust"
command = ["rust-analyzer", "scip", ".", "--output", "{output}"]
position_encoding = "utf8"
extensions = ["rs"]
grammar = ".mara/code/rust.wasm"
query = ".mara/code/rust.scm"
"#;

pub const SCHEMA: &str = r#"format_version: 3
flavours:
  requirement:
    description: An obligation.
    use_when:
      - State an obligation.
    avoid_when: []
    distinguish_from: {}
    id_prefix: REQ-
    body: required
    fields:
      status: {type: enum, required: true, values: [draft, accepted]}
      priority: {type: integer}
      weight: {type: number}
      critical: {type: boolean}
      concern: {type: string, repeatable: true}
      kind: {type: enum, values: [functional, quality]}
  design:
    description: A solution.
    use_when: []
    avoid_when: []
    distinguish_from: {}
    id_prefix: DES-
    body: optional
    fields:
      status: {type: enum, required: true, values: [draft, accepted, retired]}
relations:
  satisfies:
    description: The design satisfies the requirement.
    source: [design]
    target: [requirement]
    inverse: satisfied_by
    acyclic: {severity: error}
  depends_on:
    description: The source needs the target.
    source: [requirement, design]
    target: [requirement, design]
    inverse: required_by
  related_to:
    description: An association without direction.
    source: [requirement, design]
    target: [requirement, design]
    symmetric: true
  implements:
    description: Code implements the requirement.
    source: []
    target: [requirement]
    code_source: true
    inverse: implemented_by
  sourced_from:
    description: An external source.
    source: [requirement]
    target: []
    external: true
"#;

pub const REQUIREMENTS: &str = "# Requirements

Narrative names [[REQ-A]], [[01M7FX0A000000000000000003]], [[satisfies:REQ-A]] and [[related_to:REQ-A]].

:::mara requirement REQ-A
:mid: 01M7FX0A000000000000000001
:title: First requirement
:status: accepted
:priority: 3
:weight: 0.5
:critical: true
:concern: safety
:concern: speed
:kind: functional
:depends_on: REQ-B
:related_to: DES-B
:implemented_by: code:src/lib.rs
:sourced_from: external:https://example.com/spec
:satisfied_by: DES-B

Body naming [[DES-B]], [[depends_on:DES-B]], [[required_by:REQ-B]], [[related_to:REQ-B]] and [[implemented_by:code:src/main.rs]].

Section
-------

Before the break.

***

After the break.
:::

:::mara requirement REQ-B
:mid: 01M7FX0A000000000000000002
:title: Second requirement
:status: draft
:::
";

pub const DESIGNS: &str = "# Designs

:::mara design DES-B
:mid: 01M7FX0A000000000000000003
:title: The design
:status: accepted
:satisfies: REQ-A

Satisfies [[REQ-A]].
:::
";

/// The fixture of every mapping row.
pub fn fixture() -> Project {
    let project = Project::empty();
    project.write(".mara/project.toml", CONFIG);
    project.write(".mara/schema.yaml", SCHEMA);
    project.write(".mara/rules.yaml", "- id: rule:example\n");
    project.write("docs/requirements.mara.md", REQUIREMENTS);
    project.write("docs/design/designs.mara.md", DESIGNS);
    project
}

#[test]
fn converts_each_mapping_row_and_reports_what_it_leaves_out() {
    let project = fixture();
    let run = project.convert();
    let a = format!("[REQ-A](#{MID_A})");
    let b = format!("[REQ-B](#{MID_B})");
    let d = format!("[DES-B](design/designs.mara.md#{MID_D})");
    let expected = format!(
        "# Requirements

Narrative names {a}, {d}, {a} and [[related_to:REQ-A]].

---

<a id=\"{MID_A}\"></a>

## First requirement

| Type | Requirement |
| --- | --- |
| ID | REQ-A |
| Status | Accepted |
| Priority | 3 |
| Weight | 0.5 |
| Critical | true |
| Concern | safety |
| Concern | speed |
| Kind | Functional |
| Depends on | {b} |
| Depends on | {d} |

Body naming {d}, {d}, {b}, [[related_to:REQ-B]] and [[implemented_by:code:src/main.rs]].

## Section

Before the break.

<hr>

After the break.

---

<a id=\"{MID_B}\"></a>

## Second requirement

| Type | Requirement |
| --- | --- |
| ID | REQ-B |
| Status | Draft |
| Depends on | {a} |
"
    );
    assert_eq!(project.read("docs/requirements.mara.md"), expected);
    let a_from_design = format!("[REQ-A](../requirements.mara.md#{MID_A})");
    let expected = format!(
        "# Designs

---

<a id=\"{MID_D}\"></a>

## The design

| Type | Design |
| --- | --- |
| ID | DES-B |
| Status | Accepted |
| Satisfies | {a_from_design} |

Satisfies {a_from_design}.
"
    );
    assert_eq!(project.read("docs/design/designs.mara.md"), expected);
    assert_eq!(
        project.read(".mara/schema.toml"),
        r#"format_version = 1
statuses = ["draft", "accepted", "retired"]

[types.requirement]
id_prefix = "REQ-"
description = "An obligation."

[types.requirement.fields.priority]
kind = "text"

[types.requirement.fields.weight]
kind = "text"

[types.requirement.fields.critical]
kind = "text"

[types.requirement.fields.concern]
kind = "text"
repeatable = true

[types.requirement.fields.kind]
kind = "enum"
values = ["functional", "quality"]

[types.design]
id_prefix = "DES-"
description = "A solution."

[relations.satisfies]
inverse = "satisfied_by"
description = "The design satisfies the requirement."
targets = { design = ["requirement"] }
acyclic = true

[relations.depends_on]
inverse = "required_by"
description = "The source needs the target."
targets = { requirement = ["requirement", "design"], design = ["requirement", "design"] }

[relations.implements]
inverse = "implemented_by"
description = "Code implements the requirement."
targets = { code = ["requirement"] }
"#
    );
    assert_eq!(
        project.read(".mara/config.toml"),
        "format_version = 1\nschema = \".mara/schema.toml\"\n\n[documents]\nformat_version = 1\ninclude = [\"docs/**/*.mara.md\"]\n"
    );

    let entries = run.entries();
    assert_eq!(report(&project), entries);
    let has = |path: &str, line: u64, text: &str| {
        assert!(
            entries
                .iter()
                .any(|(p, l, message)| p == path && *l == line && message.contains(text)),
            "no entry at {path}:{line} with {text:?}: {entries:#?}"
        );
    };
    let docs = "docs/requirements.mara.md";
    let schema = ".mara/schema.yaml";
    let config = ".mara/project.toml";
    has(config, 4, "project name");
    has(config, 10, "the YAML rule files `.mara/rules.yaml`");
    has(config, 14, "code language `rust`");
    has(
        schema,
        3,
        "the guidance `use_when` of flavour `requirement`",
    );
    has(
        schema,
        13,
        "field `priority` of flavour `requirement` has type `integer`",
    );
    has(schema, 14, "has type `number`");
    has(schema, 15, "has type `boolean`");
    has(schema, 24, "`body: optional` of flavour `design`");
    has(
        schema,
        39,
        "relation `related_to` is left out: it is symmetric",
    );
    has(
        schema,
        50,
        "relation `sourced_from` is left out: it leads to external addresses",
    );
    has(
        docs,
        3,
        "`[[satisfies:REQ-A]]` in narrative outside an item becomes a mention link",
    );
    has(docs, 3, "`[[related_to:REQ-A]]` stays as text");
    has(docs, 16, "`:related_to: DES-B` is left out");
    has(docs, 17, "`:implemented_by: code:src/lib.rs` is left out");
    has(
        docs,
        18,
        "`:sourced_from: external:https://example.com/spec` is left out",
    );
    has(docs, 21, "`[[related_to:REQ-B]]` stays as text");
    has(
        docs,
        21,
        "`[[implemented_by:code:src/main.rs]]` stays as text",
    );
    has(docs, 33, "item `REQ-B` has an empty body");
    assert_eq!(entries.len(), 18, "{entries:#?}");

    // Valid but for the item reported for the author to complete.
    let validation = project.mara(&["project", "validate"]);
    let diagnostics: Vec<(&str, &str)> = validation.json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d["code"].as_str().unwrap(),
                d["id"].as_str().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(diagnostics, [("empty-body", "REQ-B")], "{validation:?}");
}

#[test]
fn keeps_brace_alternatives_and_character_classes_as_written_and_reports_them() {
    let project = fixture();
    let config = CONFIG.replace(
        "include = [\"docs/**/*.mara.md\"]",
        "include = [\"docs/{requirements,other}.mara.md\", \"docs/design/[dx]esigns.mara.md\"]",
    );
    project.write(".mara/project.toml", config);
    project.write("docs/unmatched.mara.md", "# Not a document\n\n[[REQ-A]]\n");
    let run = project.convert();
    assert!(project.read(".mara/config.toml").ends_with(
        "include = [\"docs/{requirements,other}.mara.md\", \"docs/design/[dx]esigns.mara.md\"]\n"
    ));
    // The documents that 0.3.0 read through those patterns are converted.
    assert!(
        project
            .read("docs/requirements.mara.md")
            .contains(&format!("<a id=\"{MID_A}\"></a>"))
    );
    assert!(
        project
            .read("docs/design/designs.mara.md")
            .contains(&format!("<a id=\"{MID_D}\"></a>"))
    );
    assert_eq!(
        project.read("docs/unmatched.mara.md"),
        "# Not a document\n\n[[REQ-A]]\n"
    );
    let reported: Vec<(String, u64)> = run
        .entries()
        .into_iter()
        .filter(|(_, _, message)| message.contains("is kept as written"))
        .map(|(path, line, _)| (path, line))
        .collect();
    assert_eq!(
        reported,
        [
            (".mara/project.toml".to_owned(), 8),
            (".mara/project.toml".to_owned(), 8)
        ]
    );
}

#[test]
fn gives_items_without_a_status_the_status_named_for_the_run() {
    let project = Project::empty();
    project.write(".mara/project.toml", CONFIG);
    // As the 0.3.0 `minimal` template: no flavour has a status field.
    project.write(
        ".mara/schema.yaml",
        "format_version: 3\nflavours:\n  requirement:\n    description: An obligation.\n    use_when: [x]\n    avoid_when: []\n    distinguish_from: {}\n    id_prefix: REQ-\n    body: required\n    fields: {}\nrelations: {}\n",
    );
    let document = format!(":::mara requirement REQ-A\n:mid: {MID_A}\n:title: A\n\nBody.\n:::\n");
    project.write("docs/a.mara.md", &document);
    let before = project.stamped();
    let refused = project.mara(&["project", "convert"]);
    assert_eq!(
        (refused.status, refused.code()),
        (2, "invalid-argument"),
        "{refused:?}"
    );
    assert_eq!(
        refused.diagnostics(),
        [("docs/a.mara.md".to_owned(), 1, "missing-key".to_owned())]
    );
    assert_eq!(project.stamped(), before, "nothing written");

    project.convert_with_status("Draft");
    let item = &project.items("docs/a.mara.md").items[0];
    assert_eq!(item.value("status"), Some("Draft"));
    assert!(
        project
            .read(".mara/schema.toml")
            .contains("statuses = [\"draft\"]\n")
    );
    assert_eq!(project.mara(&["project", "validate"]).status, 0);

    // An item without a status among items that have one.
    let project = fixture();
    project.write(
        "docs/design/designs.mara.md",
        DESIGNS.replace(":status: accepted\n", ""),
    );
    project.convert_with_status("retired");
    let item = &project.items("docs/design/designs.mara.md").items[0];
    assert_eq!(item.value("status"), Some("Retired"));
    assert!(
        project
            .read(".mara/schema.toml")
            .contains("statuses = [\"draft\", \"accepted\", \"retired\"]\n")
    );
}

#[test]
fn writes_nothing_when_two_values_or_statuses_become_one_label() {
    let project = fixture();
    let schema = SCHEMA
        .replace(
            "values: [functional, quality]",
            "values: [In progress, in_progress, done]",
        )
        .replace(
            "values: [draft, accepted, retired]",
            "values: [Draft, accepted, retired]",
        );
    project.write(".mara/schema.yaml", schema);
    let before = project.stamped();
    let refused = project.mara(&["project", "convert"]);
    assert_eq!(
        (refused.status, refused.code()),
        (1, "invalid-project"),
        "{refused:?}"
    );
    assert_eq!(
        refused.diagnostics(),
        [
            (
                ".mara/schema.yaml".to_owned(),
                17,
                "duplicate-name".to_owned()
            ),
            (
                ".mara/schema.yaml".to_owned(),
                26,
                "duplicate-name".to_owned()
            ),
        ]
    );
    let messages = refused.json["error"]["diagnostics"].to_string();
    assert!(
        messages.contains("`In progress` and `in_progress`"),
        "{messages}"
    );
    assert!(messages.contains("`draft` and `Draft`"), "{messages}");
    assert_eq!(project.stamped(), before, "nothing written");
}

impl Project {
    pub fn convert_with_status(&self, status: &str) {
        let run = self.mara(&["project", "convert", "--status", status]);
        assert_eq!(run.status, 0, "{run:?}");
    }
}

/// The booleans 0.3.0 read, in any spelling it took; a value that cannot be read as what its
/// key needs, and a YAML merge key, are reported.
#[test]
fn reads_the_yaml_booleans_0_3_0_read_and_reports_what_it_cannot_read() {
    let project = fixture();
    let schema = SCHEMA
        .replace(
            "      concern: {type: string, repeatable: true}\n",
            "      concern: {type: string, required: True, repeatable: YES}\n      notes: &notes {type: string, required: maybe}\n      rationale: {<<: *notes}\n",
        )
        .replace("acyclic: {severity: error}", "acyclic: true");
    project.write(".mara/schema.yaml", schema);
    let run = project.convert();
    let converted = project.read(".mara/schema.toml");
    assert!(
        converted.contains("[types.requirement.fields.concern]\nkind = \"text\"\nrequired = true\nrepeatable = true\n"),
        "{converted}"
    );
    assert!(
        converted.contains("[types.requirement.fields.notes]\nkind = \"text\"\n\n"),
        "{converted}"
    );
    let messages: Vec<(u64, String)> = run
        .entries()
        .into_iter()
        .filter(|(path, _, _)| path == ".mara/schema.yaml")
        .map(|(_, line, message)| (line, message))
        .collect();
    let has = |line: u64, text: &str| {
        assert!(
            messages.iter().any(|(l, m)| *l == line && m.contains(text)),
            "no entry at line {line} with {text:?}: {messages:#?}"
        );
    };
    has(
        17,
        "`required` of field `notes` of flavour `requirement` is left out: it is not `true` or `false`",
    );
    has(18, "the YAML merge key `<<` is not applied");
    has(
        35,
        "`acyclic` of relation `satisfies` is left out: it is not a mapping",
    );
}

/// A field that the flavour declares is no relation, even when another flavour's relation has
/// its name as its inverse.
#[test]
fn reads_a_declared_field_as_a_field_before_a_relation_of_its_name() {
    let project = fixture();
    let schema = SCHEMA.replace(
        "relations:\n",
        "  note:\n    description: A note.\n    use_when: []\n    avoid_when: []\n    distinguish_from: {}\n    id_prefix: NOTE-\n    body: required\n    fields:\n      status: {type: enum, values: [draft]}\n      required_by: {type: string}\nrelations:\n",
    );
    project.write(".mara/schema.yaml", schema);
    project.write(
        "docs/notes.mara.md",
        "# Notes\n\n:::mara note NOTE-A\n:mid: 01M7FX0A000000000000000009\n:title: A note\n:status: draft\n:required_by: Compliance policy\n\nText.\n:::\n",
    );
    let run = project.convert();
    let item = &project.items("docs/notes.mara.md").items[0];
    assert_eq!(item.value("required_by"), Some("Compliance policy"));
    let about = run
        .entries()
        .into_iter()
        .filter(|(path, _, _)| path == "docs/notes.mara.md")
        .collect::<Vec<_>>();
    assert_eq!(about, [], "nothing of the note is left out");
    let validation = project.mara(&["project", "validate"]);
    let codes: Vec<&str> = validation.json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, ["empty-body"], "{validation:?}");
}

/// A section in the place of a mapping is reported at its line. One without a value is absent, as
/// 0.3.0 read it, and so is an empty mapping.
// @mara verifies REQ-CONVERT-DIRECTIVE-CORPUS
#[test]
fn reports_a_section_that_is_no_mapping_and_takes_an_empty_one_as_absent() {
    let part = |from: &str, to: &str| {
        let start = SCHEMA.find(from).unwrap();
        let end = start + SCHEMA[start..].find(to).unwrap();
        &SCHEMA[start..end]
    };
    let fields = part(
        "    fields:\n      status: {type: enum, required: true, values: [draft, accepted, retired]}\n",
        "relations:",
    );
    let relations = &SCHEMA[SCHEMA.find("relations:").unwrap()..];
    let flavours = part("flavours:", "relations:");
    let cases = [
        (fields, "    fields:", 25, "`fields` of flavour `design`"),
        (relations, "relations:", 27, "`relations` of the schema"),
        (flavours, "flavours:", 2, "`flavours` of the schema"),
    ];
    for (section, key, line, what) in cases {
        for (value, reported) in [
            ("text", true),
            ("[a, b]", true),
            ("[]", true),
            ("", false),
            ("null", false),
            ("NULL", false),
            ("{}", false),
        ] {
            let project = fixture();
            let schema = SCHEMA.replace(section, &format!("{key} {value}\n"));
            project.write(".mara/schema.yaml", schema);
            let run = project.mara(&["project", "convert", "--status", "draft"]);
            assert_eq!(run.status, 0, "{key} {value}: {run:?}");
            let about: Vec<_> = (run.entries().into_iter())
                .filter(|(path, _, message)| {
                    path == ".mara/schema.yaml" && message.contains("it is not a mapping")
                })
                .map(|(_, line, message)| (line, message))
                .collect();
            let message = format!(
                "{what} is left out: it is not a mapping, so the conversion cannot read it; \
                 correct it in the 0.3.0 schema and convert again"
            );
            let expected = if reported {
                vec![(line, message)]
            } else {
                vec![]
            };
            assert_eq!(about, expected, "{key} {value}");
        }
    }
}

/// 0.3.0 read a document below a directory whose name is not UTF-8. The conversion cannot, so it
/// refuses the project and names the document. A document that 0.3.0 did not read refuses nothing.
// macOS file systems take no name that is not UTF-8.
// @mara verifies REQ-CONVERT-DIRECTIVE-CORPUS
#[cfg(target_os = "linux")]
#[test]
fn refuses_a_document_below_a_directory_whose_name_is_not_utf8() {
    use std::ffi::OsStr;
    use std::fs;
    use std::os::unix::ffi::OsStrExt as _;
    use std::os::unix::fs::{PermissionsExt as _, symlink};
    use std::path::PathBuf;
    use std::process::Command;

    use crate::stops::MadeWritable;

    let write = |project: &Project, path: &[u8], contents: &str| {
        let path = project.root.join(OsStr::from_bytes(path));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    };
    let project = fixture();
    write(&project, b"docs/caf\xe9/deep/new.mara.md", "# New\n");
    let before = project.stamped();
    let refused = project.mara(&["project", "convert"]);
    assert_eq!(
        (refused.status, refused.code()),
        (1, "invalid-project"),
        "{refused:?}"
    );
    let path = "docs/caf\u{fffd}/deep/new.mara.md";
    assert_eq!(
        refused.diagnostics(),
        [(path.to_owned(), 1, "io-error".to_owned())]
    );
    let message = &refused.json["error"]["diagnostics"][0]["message"];
    assert_eq!(
        message,
        &format!(
            "{path} is below a directory whose name is not UTF-8, so the conversion cannot read \
             it: rename the directory"
        )
    );
    assert_eq!(project.stamped(), before, "nothing written");

    let new = "# New\n";
    type Files<'a> = &'a [(&'a [u8], &'a str)];
    let beside: [(&str, Files); 8] = [
        ("no document", &[(b"docs/caf\xe9/notes.md", new)]),
        ("no include pattern", &[(b"caf\xe9/new.mara.md", new)]),
        (
            "ignored as bytes",
            &[
                (b".gitignore", "caf?/\n"),
                (b"docs/caf\xe9/new.mara.md", new),
            ],
        ),
        (
            "ignored by the directory",
            &[
                (b"docs/caf\xe9/.gitignore", "*.mara.md\n"),
                (b"docs/caf\xe9/new.mara.md", new),
            ],
        ),
        (
            "ignored beside a pattern that is none",
            &[
                (b"docs/caf\xe9/.gitignore", "*.mara.md\na{b\n"),
                (b"docs/caf\xe9/new.mara.md", new),
            ],
        ),
        (
            "ignored below the directory",
            &[
                (b"docs/caf\xe9/.gitignore", "/out/\n"),
                (b"docs/caf\xe9/out/new.mara.md", new),
            ],
        ),
        (
            "another project",
            &[
                (b"docs/caf\xe9/.mara/config.toml", ""),
                (b"docs/caf\xe9/new.mara.md", new),
            ],
        ),
        ("only the file's name", &[(b"docs/caf\xe9.mara.md", new)]),
    ];
    let mut plain = fixture().convert().json;
    let files = plain["files"].take();
    for (what, contents) in beside {
        let project = fixture();
        for (path, contents) in contents {
            write(&project, path, contents);
        }
        assert_eq!(project.convert().json["files"], files, "{what}");
    }

    // 0.3.0 applied the ignore files above the project, and a file's other patterns when one is none.
    let outer = Project::empty();
    write(&outer, b".gitignore", "new.mara.md\n");
    let project = Project {
        root: outer.path("inner"),
        _dir: outer._dir,
    };
    for (path, contents) in fixture().tree() {
        project.write(&path, contents);
    }
    write(&project, b"docs/caf\xe9/new.mara.md", new);
    let included = project
        .root
        .join(OsStr::from_bytes(b"docs/caf\xe9/.gitignore"));
    fs::write(&included, "!new.mara.md\na{b\n").unwrap();
    assert_eq!(project.mara(&["project", "convert"]).status, 1);
    fs::remove_file(included).unwrap();
    assert_eq!(project.convert().json["files"], files);

    // Opening a FIFO blocks, so none is opened, also through a link, in a directory or at the root.
    let fifo = |path: PathBuf| {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        assert!(Command::new("mkfifo").arg(path).status().unwrap().success());
    };
    let project = fixture();
    write(&project, b"docs/caf\xe9/notes.md", new);
    fifo(project.path("other/.gitignore"));
    fs::create_dir(project.path("linked")).unwrap();
    symlink("../other/.gitignore", project.path("linked/.gitignore")).unwrap();
    assert_eq!(project.convert().json["files"], files);
    let project = fixture();
    write(&project, b"docs/caf\xe9/new.mara.md", new);
    fifo(project.path("other/.gitignore"));
    assert_eq!(project.mara(&["project", "convert"]).status, 1);
    let project = fixture();
    write(&project, b"docs/caf\xe9/notes.md", new);
    fifo(project.path("other/fifo"));
    symlink("other/fifo", project.path(".gitignore")).unwrap();
    assert_eq!(project.convert().json["files"], files);

    // A document is refused also where Mara cannot tell what applies to it. Without one, nothing is.
    let unclear: [(&[u8], &str); 2] = [
        (b"docs/caf\xe9/.gitignore", "a{b\n"),
        (b"docs/caf\xe9/.mara", "a link"),
    ];
    for (path, contents) in unclear {
        for document in [false, true] {
            let project = fixture();
            write(&project, b"docs/caf\xe9/notes.md", new);
            if contents == "a link" {
                symlink("elsewhere", project.root.join(OsStr::from_bytes(path))).unwrap();
            } else {
                write(&project, path, contents);
            }
            if document {
                write(&project, b"docs/caf\xe9/new.mara.md", new);
            }
            let run = project.mara(&["project", "convert"]);
            assert_eq!(run.status, i32::from(document), "{contents}: {run:?}");
            if document {
                let path = "docs/caf\u{fffd}/new.mara.md".to_owned();
                assert_eq!(run.diagnostics(), [(path, 1, "io-error".to_owned())]);
            }
        }
    }

    // One that cannot be listed refuses the project only where a pattern can match.
    for (include, status) in [
        (r#""docs/*.mara.md", "docs/design/*.mara.md""#, 0),
        (r#""docs/**.mara.md", "docs/design/**.mara.md""#, 0),
        (r#""docs/{*,design/*}.mara.md", "docs/**/*.txt""#, 1),
        (r#""docs/*.mara.md", "docs/design/*", "docs/**/*.txt""#, 0),
        (r#""{docs,docs/design}/*.mara.md""#, 1),
        (r#""docs/*.mara.md", "docs/{design,caf?}/*.mara.md""#, 1),
        (r#""docs/**/*.mara.md""#, 1),
    ] {
        let project = fixture();
        let config = CONFIG.replace(r#""docs/**/*.mara.md""#, include);
        project.write(".mara/project.toml", config);
        write(&project, b"docs/caf\xe9/notes.md", new);
        let directory = MadeWritable(project.root.join(OsStr::from_bytes(b"docs/caf\xe9")));
        fs::set_permissions(&directory.0, fs::Permissions::from_mode(0o000)).unwrap();
        let run = project.mara(&["project", "convert"]);
        drop(directory);
        assert_eq!(run.status, status, "{include}: {run:?}");
        if status == 1 {
            let path = "docs/caf\u{fffd}".to_owned();
            assert_eq!(run.diagnostics(), [(path, 1, "io-error".to_owned())]);
        }
    }
}
