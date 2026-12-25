//! The scan inputs: everything that decides which items, code links and tests Mara finds in a
//! project, besides the project's documents and code. The scan hash is one value for all of them.

use std::collections::BTreeMap;

use crate::code::SCANNER_VERSION;
use crate::config::{
    CHECKSUM_PREFIX, CONFIG_PATH, Config, Consumer, Entry, GrammarPin, Language, Named,
    PathSetting, Rules, TestsPin,
};
use crate::document::PARSER_VERSION;
use crate::hash::{Hash, KeyHasher};
use crate::json;
use crate::program::ProgramInput;

/// The version of what the scan hash covers and how.
const SCAN_VERSION: u32 = 1;

/// Mara's release: selecting files, matching `.gitignore` patterns and running a grammar have no
/// version of their own, and a hash is compared with one that another release wrote.
const RELEASE: &str = env!("CARGO_PKG_VERSION");

/// One thing that the scan hash covers. No two of a project have the same kind, name and path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanInput {
    pub kind: Kind,
    /// What has the version, the dotted key of the setting, or what the file is: `schema`,
    /// `program` or `gitignore`.
    pub name: String,
    /// The file that holds it, relative to the project root; empty for a version.
    pub path: String,
    /// The value as TOML; for a file, the hash of what counts of its contents.
    pub value: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Version,
    Setting,
    File,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Version => "version",
            Kind::Setting => "setting",
            Kind::File => "file",
        }
    }
}

// @mara implements REQ-SCAN-HASH
/// The hash of all `inputs` of a project ([`scan_inputs`]).
pub fn scan_hash(inputs: &[ScanInput]) -> Hash {
    let mut key = KeyHasher::new("mara scan", SCAN_VERSION);
    for input in inputs {
        let ScanInput {
            kind,
            name,
            path,
            value,
        } = input;
        for part in [kind.name(), name, path, value] {
            key.bytes(part.as_bytes());
        }
    }
    key.finish()
}

// @mara implements REQ-SCAN-CHANGES
/// The scan inputs of a project with the configuration `config`, the contents hash `schema` of its
/// schema, the declared `programs` by path, and `ignores`, the [`ignore_patterns`] of each
/// `.gitignore` file that applies where an input can be, by the path of its directory.
///
/// Every value is taken as Mara reads it, so that a comment of the configuration or a line that
/// shifts a setting changes nothing, and every path is relative to the project root.
pub fn scan_inputs(
    config: &Config,
    schema: Option<&Hash>,
    programs: &BTreeMap<String, ProgramInput>,
    ignores: &BTreeMap<String, Hash>,
) -> Vec<ScanInput> {
    let mut inputs = Vec::new();
    for (name, value) in [
        ("mara", quoted(RELEASE)),
        ("document_parser", PARSER_VERSION.to_string()),
        ("code_scanner", SCANNER_VERSION.to_string()),
        ("scan_hash", SCAN_VERSION.to_string()),
    ] {
        inputs.push(ScanInput {
            kind: Kind::Version,
            name: name.to_owned(),
            path: String::new(),
            value,
        });
    }
    add_config(&mut inputs, config);
    let schema = config.schema.iter().zip(schema);
    let schema = schema.map(|(setting, hash)| ("schema", setting.path.clone(), hash));
    let programs = programs
        .iter()
        .map(|(path, program)| ("program", path.clone(), &program.hash));
    let ignores = ignores.iter().map(|(directory, patterns)| {
        let path = match directory.as_str() {
            "" => ".gitignore".to_owned(),
            directory => format!("{directory}/.gitignore"),
        };
        ("gitignore", path, patterns)
    });
    for (name, path, hash) in schema.chain(programs).chain(ignores) {
        inputs.push(ScanInput {
            kind: Kind::File,
            name: name.to_owned(),
            path,
            value: hash.to_string(),
        });
    }
    inputs
}

/// The hash of the patterns of one `.gitignore` file, in the file's order; `None` without any.
pub fn ignore_patterns<'p>(patterns: impl IntoIterator<Item = &'p str>) -> Option<Hash> {
    let mut patterns = patterns.into_iter().peekable();
    patterns.peek()?;
    let mut key = KeyHasher::new("mara ignore patterns", SCAN_VERSION);
    patterns.for_each(|pattern| key.bytes(pattern.as_bytes()));
    Some(key.finish())
}

// The patterns below name every field, so that a new setting does not compile until this says
// whether it counts. Only the lines of settings do not. A default counts as the same value written
// out, and an optional list that is absent as an empty one.

fn add_config(inputs: &mut Vec<ScanInput>, config: &Config) {
    let Config {
        schema,
        include,
        rules,
        code,
    } = config;
    if let Some(PathSetting { path, line: _ }) = schema {
        set(inputs, "schema", quoted(path));
    }
    if let Some(include) = include {
        set(inputs, "documents.include", paths(include));
    }
    if let Some(rules) = rules {
        add_rules(inputs, rules);
    }
    // The first language whose pattern matches a file reads it, so their order counts.
    let languages = code.iter().map(|language| language.name.as_str());
    set(inputs, "code.languages", array(languages));
    code.iter()
        .for_each(|language| add_language(inputs, language));
}

fn add_language(inputs: &mut Vec<ScanInput>, language: &Language) {
    let Language {
        name,
        include,
        prefixes,
        grammar,
        tests,
        keep_pins,
    } = language;
    let mut set = |key: &str, value| set(inputs, &format!("code.languages.{name}.{key}"), value);
    set("include", paths(include));
    let prefixes = prefixes.iter().map(String::as_str);
    set("comment_prefixes", array(prefixes));
    if let Some(pin) = grammar {
        let GrammarPin {
            version,
            checksum,
            repository,
            line: _,
        } = pin;
        set("grammar.version", quoted(version));
        set("grammar.checksum", pinned(checksum));
        if let Some(url) = repository {
            set("grammar.repository", quoted(url));
        }
    }
    if let Some(pin) = tests {
        let TestsPin {
            commit,
            checksum,
            line: _,
        } = pin;
        set("tests.commit", quoted(commit));
        set("tests.checksum", pinned(checksum));
    }
    set("keep_pins", keep_pins.to_string());
}

fn add_rules(inputs: &mut Vec<ScanInput>, rules: &Rules) {
    let Rules {
        programs,
        time_limit: _,
        line: _,
        entries,
    } = rules;
    set(inputs, "rules.programs", paths(programs));
    let limit = rules.time_limit_seconds().to_string();
    set(inputs, "rules.time_limit_seconds", limit);
    entries.iter().for_each(|entry| add_entry(inputs, entry));
}

fn add_entry(inputs: &mut Vec<ScanInput>, entry: &Entry) {
    let Entry {
        kind,
        name,
        line: _,
        program,
        description,
        inputs: supplied,
        consumer,
    } = entry;
    let mut set = |key: &str, value| set(inputs, &format!("{}.{name}.{key}", kind.table()), value);
    set("program", quoted(&program.path));
    let default_description = match consumer {
        Consumer::Rows { relation } => {
            set("relation", quoted(&relation.name));
            None
        }
        Consumer::Invariant {
            relation,
            severity,
            message,
        } => {
            set("relation", quoted(&relation.name));
            set("severity", quoted(severity.as_str()));
            set("message", quoted(message));
            Some(message)
        }
        Consumer::Gate {
            subjects,
            conditions,
            unavailable,
        } => {
            set("subjects", names(subjects));
            set("conditions", names(conditions));
            if !unavailable.is_empty() {
                set("unavailable", names(unavailable));
            }
            None
        }
    };
    if Some(description) != default_description {
        set("description", quoted(description));
    }
    if !supplied.is_empty() {
        set("inputs", names(supplied));
    }
}

fn set(inputs: &mut Vec<ScanInput>, name: &str, value: String) {
    inputs.push(ScanInput {
        kind: Kind::Setting,
        name: name.to_owned(),
        path: CONFIG_PATH.to_owned(),
        value,
    });
}

fn quoted(text: &str) -> String {
    let mut value = String::new();
    json::string(&mut value, text);
    value
}

fn pinned(checksum: &Hash) -> String {
    quoted(&format!("{CHECKSUM_PREFIX}{checksum}"))
}

fn array<'v>(values: impl IntoIterator<Item = &'v str>) -> String {
    let values: Vec<String> = values.into_iter().map(quoted).collect();
    format!("[{}]", values.join(", "))
}

fn paths(settings: &[PathSetting]) -> String {
    array(settings.iter().map(|setting| setting.path.as_str()))
}

fn names(named: &[Named]) -> String {
    array(named.iter().map(|named| named.name.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::parse_config;

    const CONFIG: &str = r##"format_version = 1
schema = ".mara/schema.toml"
[documents]
format_version = 1
include = ["docs/**/*.mara.md"]
[code]
format_version = 1
[code.languages.rust]
include = ["src/**/*.rs"]
comment_prefixes = ["//"]
grammar = { version = "0.24.2", checksum = "blake3:1111111111111111111111111111111111111111111111111111111111111111" }
tests = { commit = "2222222222222222222222222222222222222222", checksum = "blake3:3333333333333333333333333333333333333333333333333333333333333333" }
[code.languages.shell]
include = ["scripts/*.sh"]
comment_prefixes = ["#"]
[rules]
programs = [".mara/rules/*.dl"]
[queries.owners]
program = ".mara/rules/a.dl"
relation = "owner"
description = "Owners"
inputs = ["team"]
[invariants.owned]
program = ".mara/rules/a.dl"
relation = "unowned"
severity = "error"
message = "No owner"
[gates.ready]
program = ".mara/rules/a.dl"
description = "Ready"
subjects = ["owner"]
conditions = ["unowned"]
unavailable = ["unknown"]
"##;

    fn config_inputs(text: &str) -> Vec<ScanInput> {
        let (config, diagnostics) = parse_config(text.as_bytes());
        assert_eq!(diagnostics, [], "{text}");
        scan_inputs(&config, None, &BTreeMap::new(), &BTreeMap::new())
    }

    /// Each input that `before` and `after` do not share, as `name: old value -> new value`.
    fn changes(before: &[ScanInput], after: &[ScanInput]) -> Vec<String> {
        let value = |inputs: &[ScanInput], one: &ScanInput| {
            let same = |other: &&ScanInput| {
                (other.kind, &other.name, &other.path) == (one.kind, &one.name, &one.path)
            };
            let found: Vec<_> = inputs.iter().filter(same).collect();
            assert!(found.len() < 2, "{found:?}");
            found.first().map(|input| input.value.clone())
        };
        let added = (after.iter()).filter(|input| value(before, input).is_none());
        (before.iter().chain(added))
            .filter_map(|input| {
                let [old, new] = [before, after].map(|inputs| value(inputs, input));
                let place = match input.kind {
                    Kind::File => &input.path,
                    _ => &input.name,
                };
                let [from, to] = [&old, &new].map(|value| value.as_deref().unwrap_or("none"));
                (old != new).then(|| format!("{place}: {from} -> {to}"))
            })
            .collect()
    }

    // @mara verifies REQ-SCAN-HASH
    // @mara verifies REQ-SCAN-CHANGES
    #[test]
    fn every_setting_changes_the_hash_and_is_listed_with_its_value() {
        let base = config_inputs(CONFIG);
        let rust = "code.languages.rust";
        let entry = |key: &str, old: &str, new: &str| format!("{key}: {old} -> {new}");
        for (setting, other, expected) in [
            (
                ".mara/schema.toml",
                ".mara/other.toml",
                vec![entry(
                    "schema",
                    r#"".mara/schema.toml""#,
                    r#"".mara/other.toml""#,
                )],
            ),
            (
                "docs/**/*.mara.md",
                "docs/*.mara.md",
                vec![entry(
                    "documents.include",
                    r#"["docs/**/*.mara.md"]"#,
                    r#"["docs/*.mara.md"]"#,
                )],
            ),
            (
                "[\"src/**/*.rs\"]",
                "[\"src/**/*.rs\", \"a\\\"b\"]",
                vec![entry(
                    &format!("{rust}.include"),
                    r#"["src/**/*.rs"]"#,
                    r#"["src/**/*.rs", "a\"b"]"#,
                )],
            ),
            (
                "[\"//\"]",
                "[\"//\", \"///\"]",
                vec![entry(
                    &format!("{rust}.comment_prefixes"),
                    r#"["//"]"#,
                    r#"["//", "///"]"#,
                )],
            ),
            (
                "0.24.2",
                "0.24.3",
                vec![entry(
                    &format!("{rust}.grammar.version"),
                    r#""0.24.2""#,
                    r#""0.24.3""#,
                )],
            ),
            (
                "1\" }",
                "1\", repository = \"https://example.com/g\" }",
                vec![entry(
                    &format!("{rust}.grammar.repository"),
                    "none",
                    r#""https://example.com/g""#,
                )],
            ),
            (
                "[\"#\"]\n",
                "[\"#\"]\nkeep_pins = true\n",
                vec![entry("code.languages.shell.keep_pins", "false", "true")],
            ),
            (
                ".mara/rules/*.dl",
                ".mara/rules/a.dl",
                vec![entry(
                    "rules.programs",
                    r#"[".mara/rules/*.dl"]"#,
                    r#"[".mara/rules/a.dl"]"#,
                )],
            ),
            (
                "rules/*.dl\"]\n",
                "rules/*.dl\"]\ntime_limit_seconds = 11\n",
                vec![entry("rules.time_limit_seconds", "10", "11")],
            ),
            (
                "/a.dl\"\nrelation = \"owner\"",
                "/b.dl\"\nrelation = \"owner\"",
                vec![entry(
                    "queries.owners.program",
                    r#"".mara/rules/a.dl""#,
                    r#"".mara/rules/b.dl""#,
                )],
            ),
            (
                "relation = \"owner\"",
                "relation = \"holder\"",
                vec![entry(
                    "queries.owners.relation",
                    r#""owner""#,
                    r#""holder""#,
                )],
            ),
            (
                "\"Owners\"",
                "\"All owners\"",
                vec![entry(
                    "queries.owners.description",
                    r#""Owners""#,
                    r#""All owners""#,
                )],
            ),
            (
                "inputs = [\"team\"]",
                "",
                vec![entry("queries.owners.inputs", r#"["team"]"#, "none")],
            ),
            (
                "relation = \"unowned\"",
                "relation = \"orphan\"",
                vec![entry(
                    "invariants.owned.relation",
                    r#""unowned""#,
                    r#""orphan""#,
                )],
            ),
            (
                "severity = \"error\"",
                "severity = \"warning\"",
                vec![entry(
                    "invariants.owned.severity",
                    r#""error""#,
                    r#""warning""#,
                )],
            ),
            // The default description is no setting of its own.
            (
                "\"No owner\"",
                "\"Without owner\"",
                vec![entry(
                    "invariants.owned.message",
                    r#""No owner""#,
                    r#""Without owner""#,
                )],
            ),
            (
                "\"No owner\"",
                "\"No owner\"\ndescription = \"Owned\"",
                vec![entry("invariants.owned.description", "none", r#""Owned""#)],
            ),
            (
                "subjects = [\"owner\"]",
                "subjects = [\"holder\"]",
                vec![entry(
                    "gates.ready.subjects",
                    r#"["owner"]"#,
                    r#"["holder"]"#,
                )],
            ),
            (
                "conditions = [\"unowned\"]",
                "conditions = [\"orphan\"]",
                vec![entry(
                    "gates.ready.conditions",
                    r#"["unowned"]"#,
                    r#"["orphan"]"#,
                )],
            ),
            (
                "unavailable = [\"unknown\"]",
                "unavailable = []",
                vec![entry("gates.ready.unavailable", r#"["unknown"]"#, "none")],
            ),
        ] {
            assert!(CONFIG.contains(setting), "{setting}");
            let changed = config_inputs(&CONFIG.replacen(setting, other, 1));
            assert_eq!(changes(&base, &changed), expected);
            assert_ne!(
                scan_hash(&changed),
                scan_hash(&base),
                "{setting} -> {other}"
            );
        }
    }

    // @mara verifies REQ-SCAN-HASH
    // @mara verifies REQ-SCAN-CHANGES
    #[test]
    fn a_pin_a_name_and_the_order_of_languages_change_the_hash_and_the_list() {
        let base = config_inputs(CONFIG);
        let pin = |key: &str, prefix: &str, digit: &str, length: usize| {
            let old = digit.repeat(length);
            let new = format!("0{}", &old[1..]);
            let key = format!("code.languages.rust.{key}");
            vec![format!("{key}: \"{prefix}{old}\" -> \"{prefix}{new}\"")]
        };
        // Each setting of a renamed table is gone under the old name and listed under the new.
        let renamed = |old: &str, new: &str, settings: &[(&str, &str)]| -> Vec<String> {
            let gone =
                (settings.iter()).map(|(key, value)| format!("{old}.{key}: {value} -> none"));
            let listed =
                (settings.iter()).map(|(key, value)| format!("{new}.{key}: none -> {value}"));
            gone.chain(listed).collect()
        };
        let shell = [
            ("include", r#"["scripts/*.sh"]"#),
            ("comment_prefixes", r##"["#"]"##),
            ("keep_pins", "false"),
        ];
        let owners = [
            ("program", r#"".mara/rules/a.dl""#),
            ("relation", r#""owner""#),
            ("description", r#""Owners""#),
            ("inputs", r#"["team"]"#),
        ];
        let mut bash = renamed("code.languages.shell", "code.languages.bash", &shell);
        bash.push(r#"code.languages: ["rust", "shell"] -> ["rust", "bash"]"#.to_owned());
        for (setting, other, mut expected) in [
            (
                "blake3:11",
                "blake3:01",
                pin("grammar.checksum", "blake3:", "1", 64),
            ),
            (
                "commit = \"22",
                "commit = \"02",
                pin("tests.commit", "", "2", 40),
            ),
            (
                "blake3:33",
                "blake3:03",
                pin("tests.checksum", "blake3:", "3", 64),
            ),
            ("languages.shell]", "languages.bash]", bash),
            (
                "queries.owners",
                "queries.owned-by",
                renamed("queries.owners", "queries.owned-by", &owners),
            ),
            (
                "[queries",
                "[views",
                renamed("queries.owners", "views.owners", &owners),
            ),
        ] {
            assert!(CONFIG.contains(setting), "{setting}");
            let changed = config_inputs(&CONFIG.replacen(setting, other, 1));
            let mut found = changes(&base, &changed);
            found.sort();
            expected.sort();
            assert_eq!(found, expected);
            assert_ne!(
                scan_hash(&changed),
                scan_hash(&base),
                "{setting} -> {other}"
            );
        }
        let [start, end] = ["[code.languages.shell]", "[rules]"].map(|at| CONFIG.find(at).unwrap());
        let (shell, rust) = (&CONFIG[start..end], "[code.languages.rust]");
        let swapped = CONFIG
            .replace(shell, "")
            .replace(rust, &format!("{shell}{rust}"));
        let swapped = config_inputs(&swapped);
        assert_eq!(
            changes(&base, &swapped),
            [r#"code.languages: ["rust", "shell"] -> ["shell", "rust"]"#]
        );
        assert_ne!(scan_hash(&swapped), scan_hash(&base));
    }

    // @mara verifies REQ-SCAN-HASH
    #[test]
    fn layout_comments_and_a_default_written_out_change_nothing() {
        let base = config_inputs(CONFIG);
        for (text, other) in [
            ("[documents]", "# Which documents.\n\n[ documents ]"),
            ("/*.dl\"]\n", "/*.dl\"]\ntime_limit_seconds = 10\n"),
            ("[\"#\"]\n", "[\"#\"]\nkeep_pins = false\n"),
            ("\"No owner\"", "\"No owner\"\ndescription = \"No owner\""),
        ] {
            assert!(CONFIG.contains(text), "{text}");
            assert_eq!(
                config_inputs(&CONFIG.replacen(text, other, 1)),
                base,
                "{other}"
            );
        }
    }

    // @mara verifies REQ-SCAN-HASH
    // @mara verifies REQ-SCAN-CHANGES
    #[test]
    fn the_versions_schema_programs_and_ignore_patterns_are_listed_and_change_the_hash() {
        let (config, _) = parse_config(CONFIG.as_bytes());
        let list = |schema: Option<&str>, program: [&str; 2], ignore: (&str, &[&str])| {
            let schema = schema.map(|schema| Hash::of_bytes(schema.as_bytes()));
            let [path, contents] = program;
            let input = ProgramInput::from(contents.as_bytes().to_vec());
            let programs = BTreeMap::from([(path.to_owned(), input)]);
            let (directory, patterns) = ignore;
            let patterns = ignore_patterns(patterns.iter().copied());
            let ignores = patterns.map(|patterns| (directory.to_owned(), patterns));
            scan_inputs(
                &config,
                schema.as_ref(),
                &programs,
                &ignores.into_iter().collect(),
            )
        };
        let base = list(Some("s"), ["a", "x"], ("", &["p", "q"]));
        let mut hashes = vec![scan_hash(&base)];
        for (other, changed) in [
            (
                list(Some("t"), ["a", "x"], ("", &["p", "q"])),
                &[".mara/schema.toml"][..],
            ),
            (
                list(None, ["a", "x"], ("", &["p", "q"])),
                &[".mara/schema.toml"],
            ),
            (list(Some("s"), ["a", "y"], ("", &["p", "q"])), &["a"]),
            (list(Some("s"), ["b", "x"], ("", &["p", "q"])), &["a", "b"]),
            (
                list(Some("s"), ["a", "x"], ("src", &["p", "q"])),
                &[".gitignore", "src/.gitignore"],
            ),
            // The last pattern that matches decides, so their order counts.
            (
                list(Some("s"), ["a", "x"], ("", &["q", "p"])),
                &[".gitignore"],
            ),
            (list(Some("s"), ["a", "x"], ("", &["pq"])), &[".gitignore"]),
            (list(Some("s"), ["a", "x"], ("", &[])), &[".gitignore"]),
        ] {
            let found = changes(&base, &other);
            let found: Vec<_> = (found.iter())
                .map(|change| change.split(": ").next().unwrap())
                .collect();
            assert_eq!(found, changed);
            hashes.push(scan_hash(&other));
        }
        // No test can run another release, parser, scanner or hash.
        let release = format!("\"{}\"", env!("CARGO_PKG_VERSION"));
        for (index, (name, version)) in [
            ("mara", release),
            ("document_parser", PARSER_VERSION.to_string()),
            ("code_scanner", SCANNER_VERSION.to_string()),
            ("scan_hash", SCAN_VERSION.to_string()),
        ]
        .into_iter()
        .enumerate()
        {
            let mut other = base.clone();
            assert_eq!(
                (other[index].kind, &*other[index].name, &other[index].value),
                (Kind::Version, name, &version)
            );
            other[index].value.push('1');
            hashes.push(scan_hash(&other));
        }
        for (index, hash) in hashes.iter().enumerate() {
            assert!(!hashes[..index].contains(hash), "case {index}");
        }
    }
}
