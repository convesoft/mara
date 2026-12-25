//! The MCP side of guide tests: the instructions of the real stdio server, started inside and
//! outside disposable projects, compared with its tool list and with `mara prime`.

use std::collections::BTreeSet;
use std::path::Path;

use crate::{Dir, Server, cli};

#[path = "../support/guide.rs"]
mod shared;

use shared::{HEADING, full_guide};

/// The tools the full guide leaves to the notes.
const NOTE_TOOLS: [&str; 2] = ["project_init", "project_convert"];
/// The code spans of the guide and the notes that name no tool, parameter or option, the same in
/// `mara prime` and the instructions: REQ-AGENT-GUIDE in `docs/agents.mara.md`.
const PROSE: [&str; 24] = [
    "---",
    ".mara/config.toml",
    ".mara/project.toml",
    ":::mara",
    "<path>:<line>",
    "@mara <relation> <ID>",
    "REQ-SIGN-IN",
    "[<ID>](#<MID>)",
    "[code.languages.<name>]",
    "code",
    "diagnostics",
    "empty",
    "engineering",
    "error",
    "format_version",
    "include",
    "invalid-marker",
    "invalid-project",
    "key=value",
    "lean",
    "message",
    "status",
    "status=draft",
    "unresolved-marker",
];
/// The most characters of the instructions.
const LIMIT: usize = 3_800;

/// What a server started in `directory` with `options` tells a client.
struct Seen {
    instructions: String,
    /// Each tool's name and parameters.
    tools: Vec<(String, BTreeSet<String>)>,
}

impl Seen {
    fn of(directory: &Path, options: &[&str]) -> Seen {
        let mut server = Server::spawn(directory, options);
        let response = server.initialize();
        let instructions = response["result"]["instructions"]
            .as_str()
            .unwrap_or_else(|| panic!("no instructions: {response}"))
            .to_owned();
        let tools = (server.tools().iter())
            .map(|tool| {
                let name = tool["name"].as_str().unwrap().to_owned();
                let properties = tool["inputSchema"]["properties"].as_object().unwrap();
                (name, properties.keys().cloned().collect())
            })
            .collect();
        let (status, _) = server.finish();
        assert!(status.success());
        let length = instructions.chars().count();
        assert!(length <= LIMIT, "{length} characters:\n{instructions}");
        assert!(!instructions.contains("{{"), "{instructions}");
        Seen {
            instructions,
            tools,
        }
    }

    /// The tools the instructions name.
    fn tools_named(&self) -> BTreeSet<String> {
        let spans = spans(&self.instructions);
        (self.tools.iter())
            .map(|(name, _)| name.clone())
            .filter(|name| spans.contains(name))
            .collect()
    }

    /// Requires every tool and parameter that the instructions name to be listed: each code
    /// span names a tool or parameter, except the MCP result flag and, where `prime` holds it
    /// too, one of [`PROSE`] or the fenced example. A name such as `--title` that both hold is
    /// thus still an error: the guide's one template must write it for each surface.
    fn check_names(&self, prime: &str, bound: bool) {
        let listed: BTreeSet<String> = (self.tools.iter())
            .flat_map(|(name, parameters)| parameters.iter().chain([name]))
            .cloned()
            .collect();
        let mut shared = spans(prime);
        // A fence splits into empty spans and one with the lines of its block.
        shared.retain(|span| {
            PROSE.contains(&span.as_str()) || span.is_empty() || span.contains('\n')
        });
        let mut names: BTreeSet<String> = &spans(&self.instructions) - &shared;
        names.remove("isError");
        if bound {
            // The bound server says that its tools take no `project`, and lists none.
            assert!(!listed.contains("project"), "{listed:?}");
            names.remove("project");
        }
        let unlisted: Vec<_> = names.difference(&listed).collect();
        assert!(unlisted.is_empty(), "named but not listed: {unlisted:?}");
    }
}

/// The text of each code span of `text`.
fn spans(text: &str) -> BTreeSet<String> {
    (text.split('`').skip(1).step_by(2))
        .map(str::to_owned)
        .collect()
}

/// `mara prime` in `directory` with `options`.
fn prime(directory: &Path, options: &[&str]) -> String {
    let run = cli(directory, &[options, &["prime"]].concat());
    assert_eq!(run.status, 0, "{run:?}");
    run.json()["text"].as_str().unwrap().to_owned()
}

// @mara verifies REQ-AGENT-GUIDE
#[test]
fn in_a_project_the_full_guide_names_every_tool_it_needs_and_only_listed_ones() {
    let dir = Dir::project("engineering");
    let root = dir.root();
    let named = root.to_str().unwrap();
    let outside = Dir::new();
    let unbound = Seen::of(&root, &[]);
    let bound = Seen::of(&outside.root(), &["--project", named]);
    for (seen, bound, prime) in [
        (&unbound, false, prime(&root, &[])),
        (&bound, true, prime(&outside.root(), &["--project", named])),
    ] {
        full_guide(&seen.instructions);
        seen.check_names(&prime, bound);
        for rule in [
            "Update and delete also accept `<path>:<line>`, as do the source and target",
            "`format_version` 1",
            "clears a declared optional field if present. Edit undeclared rows by hand.",
            "`error` holds `code`, `message` and `diagnostics`",
        ] {
            assert!(prime.contains(rule), "missing {rule:?} in {prime}");
            assert!(
                seen.instructions.contains(rule),
                "missing {rule:?} in {}",
                seen.instructions
            );
        }
        for command in ["move", "rename", "validate"] {
            assert!(
                prime.contains(&format!("mara item {command} <id-or-mid>")),
                "{prime}"
            );
        }
        let text = &seen.instructions;
        assert!(
            text.contains(
                "`item_move` (`line` as for create) and `item_rename` require an ID or MID"
            )
        );
        assert!(text.contains("`item_validate` requires an ID or MID"));
        assert!(text.contains("Operation failures set `isError` to true"));
        assert!(text.contains("An unknown tool causes a JSON-RPC error"));
        let expected: BTreeSet<String> = (seen.tools.iter())
            .map(|(name, _)| name.clone())
            .filter(|name| !NOTE_TOOLS.contains(&name.as_str()))
            .collect();
        assert_eq!(seen.tools_named(), expected, "{}", seen.instructions);
        // Operations appear as tools, not as commands.
        assert!(
            !seen.instructions.contains("`mara "),
            "{}",
            seen.instructions
        );
    }
    // Only the sentence on the project differs between the bound and the unbound server.
    let own_root = "`project` overrides the root found from the server's working directory.";
    let one_project = "This server uses one project. Its tools take no `project`.";
    for (seen, sentence) in [(&unbound, own_root), (&bound, one_project)] {
        let on_project: Vec<&str> = (seen.instructions.lines())
            .filter(|line| [own_root, one_project].contains(line))
            .collect();
        assert_eq!(on_project, [sentence], "{}", seen.instructions);
    }
    let expected: Vec<&str> = (unbound.instructions.lines())
        .map(|line| if line == own_root { one_project } else { line })
        .collect();
    assert_eq!(bound.instructions.lines().collect::<Vec<_>>(), expected);
    // Found from a subdirectory, the same instructions.
    dir.write("docs/sub/a.mara.md", "Narrative.\n");
    let below = Seen::of(&root.join("docs/sub"), &[]);
    assert_eq!(below.instructions, unbound.instructions);
}

#[test]
fn outside_every_project_only_initialization_is_named() {
    let outside = Dir::new();
    let empty = Dir::new();
    let empty_path = empty.root();
    let empty_path = empty_path.to_str().unwrap();
    for (options, bound) in [(&[][..], false), (&["--project", empty_path][..], true)] {
        let seen = Seen::of(&outside.root(), options);
        assert!(
            !seen.instructions.contains(HEADING.trim_end()),
            "{}",
            seen.instructions
        );
        seen.check_names(&prime(&outside.root(), options), bound);
        for text in ["default `lean`", "`engineering`", "`empty`"] {
            assert!(seen.instructions.contains(text), "{}", seen.instructions);
        }
        let expected = BTreeSet::from(["project_init".to_owned()]);
        assert_eq!(seen.tools_named(), expected, "{}", seen.instructions);
    }
}

#[test]
fn a_legacy_project_gets_only_its_conversion() {
    let dir = Dir::new();
    dir.write(".mara/project.toml", "");
    let seen = Seen::of(&dir.root(), &[]);
    assert!(
        !seen.instructions.contains(HEADING.trim_end()),
        "{}",
        seen.instructions
    );
    seen.check_names(&prime(&dir.root(), &[]), false);
    let expected = BTreeSet::from(["project_convert".to_owned()]);
    assert_eq!(seen.tools_named(), expected, "{}", seen.instructions);
}

#[test]
fn the_instructions_depend_on_no_schema_and_no_valid_configuration() {
    let engineering = Seen::of(&Dir::project("engineering").root(), &[]);
    let lean = Seen::of(&Dir::project("lean").root(), &[]);
    assert_eq!(lean.instructions, engineering.instructions);
    let empty = Seen::of(&Dir::project("empty").root(), &[]);
    assert_eq!(empty.instructions, engineering.instructions);
    let broken = Dir::project("engineering");
    broken.write(".mara/config.toml", "format_version = 2\nunknown = [\n");
    broken.write(".mara/schema.toml", "not toml at all = = =\n");
    let seen = Seen::of(&broken.root(), &[]);
    assert_eq!(seen.instructions, engineering.instructions);
}

impl Dir {
    /// A directory initialized with `template`.
    fn project(template: &str) -> Dir {
        let dir = Dir::new();
        let run = cli(&dir.root(), &["project", "init", "--template", template]);
        assert_eq!(run.status, 0, "{run:?}");
        dir
    }
}
