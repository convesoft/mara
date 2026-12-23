//! The scan hash: one value for everything that decides which items, code links and tests Mara
//! finds in a project, besides the project's documents and code.

use std::collections::BTreeMap;

use crate::code::SCANNER_VERSION;
use crate::config::{
    Config, Consumer, Entry, GrammarPin, Language, Named, PathSetting, Rules, TestsPin,
};
use crate::document::PARSER_VERSION;
use crate::hash::{Hash, KeyHasher};
use crate::program::ProgramInput;

/// The version of what the scan hash covers and how.
const SCAN_VERSION: u32 = 1;

/// Mara's release: selecting files, matching `.gitignore` patterns and running a grammar have no
/// version of their own, and a hash is compared with one that another release wrote.
const RELEASE: &str = env!("CARGO_PKG_VERSION");

// @mara implements REQ-SCAN-HASH
/// The scan hash of a project with the configuration `config`, the contents hash `schema` of its
/// schema, the declared `programs` by path, and `ignores`, the [`ignore_patterns`] of each
/// `.gitignore` file that applies where an input can be, by the path of its directory.
///
/// Every value is taken as Mara reads it, so that a comment of the configuration or a line that
/// shifts a setting changes nothing, and every path is relative to the project root.
pub fn scan_hash(
    config: &Config,
    schema: Option<&Hash>,
    programs: &BTreeMap<String, ProgramInput>,
    ignores: &BTreeMap<String, Hash>,
) -> Hash {
    scan_hash_of(RELEASE, config, schema, programs, ignores)
}

fn scan_hash_of(
    release: &str,
    config: &Config,
    schema: Option<&Hash>,
    programs: &BTreeMap<String, ProgramInput>,
    ignores: &BTreeMap<String, Hash>,
) -> Hash {
    let mut key = KeyHasher::new("mara scan", SCAN_VERSION);
    key.bytes(release.as_bytes());
    key.u32(PARSER_VERSION);
    key.u32(SCANNER_VERSION);
    add_config(&mut key, config);
    key.optional(schema);
    list(&mut key, programs, |key, (path, program)| {
        key.bytes(path.as_bytes());
        key.hash(&program.hash);
    });
    list(&mut key, ignores, |key, (directory, patterns)| {
        key.bytes(directory.as_bytes());
        key.hash(patterns);
    });
    key.finish()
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
// whether it counts. Only the lines of settings do not.

fn add_config(key: &mut KeyHasher, config: &Config) {
    let Config {
        schema,
        include,
        rules,
        code,
    } = config;
    list(key, schema, add_path);
    list(key, include, |key, include| list(key, include, add_path));
    list(key, rules, add_rules);
    list(key, code, add_language);
}

fn add_path(key: &mut KeyHasher, setting: &PathSetting) {
    let PathSetting { path, line: _ } = setting;
    key.bytes(path.as_bytes());
}

fn add_name(key: &mut KeyHasher, named: &Named) {
    let Named { name, line: _ } = named;
    key.bytes(name.as_bytes());
}

fn add_language(key: &mut KeyHasher, language: &Language) {
    let Language {
        name,
        include,
        prefixes,
        grammar,
        tests,
        keep_pins,
    } = language;
    key.bytes(name.as_bytes());
    list(key, include, add_path);
    list(key, prefixes, |key, prefix| key.bytes(prefix.as_bytes()));
    list(key, grammar, |key, pin| {
        let GrammarPin {
            version,
            checksum,
            repository,
            line: _,
        } = pin;
        key.bytes(version.as_bytes());
        key.hash(checksum);
        list(key, repository, |key, url| key.bytes(url.as_bytes()));
    });
    list(key, tests, |key, pin| {
        let TestsPin {
            commit,
            checksum,
            line: _,
        } = pin;
        key.bytes(commit.as_bytes());
        key.hash(checksum);
    });
    key.u32(u32::from(*keep_pins));
}

fn add_rules(key: &mut KeyHasher, rules: &Rules) {
    let Rules {
        programs,
        time_limit: _,
        line: _,
        entries,
    } = rules;
    list(key, programs, add_path);
    // The limit in effect: the default counts as the same number written out.
    key.u32(rules.time_limit_seconds());
    list(key, entries, add_entry);
}

fn add_entry(key: &mut KeyHasher, entry: &Entry) {
    let Entry {
        kind,
        name,
        line: _,
        program,
        description,
        inputs,
        consumer,
    } = entry;
    key.bytes(kind.name().as_bytes());
    key.bytes(name.as_bytes());
    add_path(key, program);
    key.bytes(description.as_bytes());
    list(key, inputs, add_name);
    match consumer {
        Consumer::Rows { relation } => add_name(key, relation),
        Consumer::Invariant {
            relation,
            severity,
            message,
        } => {
            add_name(key, relation);
            key.bytes(severity.as_str().as_bytes());
            key.bytes(message.as_bytes());
        }
        Consumer::Gate {
            subjects,
            conditions,
            unavailable,
        } => {
            for relations in [subjects, conditions, unavailable] {
                list(key, relations, add_name);
            }
        }
    }
}

/// Adds the number of `items`, an absent value counting as none, then each by `add`.
fn list<T>(
    key: &mut KeyHasher,
    items: impl IntoIterator<Item = T, IntoIter: Clone>,
    mut add: impl FnMut(&mut KeyHasher, T),
) {
    let items = items.into_iter();
    key.u32(items.clone().count() as u32);
    items.for_each(|item| add(key, item));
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

    fn config_hash(text: &str) -> Hash {
        let (config, diagnostics) = parse_config(text.as_bytes());
        assert_eq!(diagnostics, [], "{text}");
        scan_hash(&config, None, &BTreeMap::new(), &BTreeMap::new())
    }

    // @mara verifies REQ-SCAN-HASH
    #[test]
    fn every_setting_changes_the_hash_and_nothing_else_in_the_file_does() {
        let base = config_hash(CONFIG);
        for (setting, other) in [
            (".mara/schema.toml", ".mara/other.toml"),
            ("docs/**/*.mara.md", "docs/*.mara.md"),
            ("languages.rust]", "languages.rust_2]"),
            ("src/**/*.rs", "src/*.rs"),
            ("[\"//\"]", "[\"//\", \"///\"]"),
            ("0.24.2", "0.24.3"),
            ("blake3:11", "blake3:01"),
            ("1\" }", "1\", repository = \"https://example.com/g\" }"),
            ("commit = \"22", "commit = \"02"),
            ("blake3:33", "blake3:03"),
            ("[\"#\"]\n", "[\"#\"]\nkeep_pins = true\n"),
            (".mara/rules/*.dl", ".mara/rules/a.dl"),
            (
                "rules/*.dl\"]\n",
                "rules/*.dl\"]\ntime_limit_seconds = 11\n",
            ),
            ("queries.owners", "queries.owned-by"),
            ("[queries", "[views"),
            (
                "/a.dl\"\nrelation = \"owner\"",
                "/b.dl\"\nrelation = \"owner\"",
            ),
            ("relation = \"owner\"", "relation = \"holder\""),
            ("\"Owners\"", "\"All owners\""),
            ("[\"team\"]", "[\"group\"]"),
            ("relation = \"unowned\"", "relation = \"orphan\""),
            ("severity = \"error\"", "severity = \"warning\""),
            ("\"No owner\"", "\"Without owner\""),
            ("subjects = [\"owner\"]", "subjects = [\"holder\"]"),
            ("conditions = [\"unowned\"]", "conditions = [\"orphan\"]"),
            ("unavailable = [\"unknown\"]", "unavailable = []"),
        ] {
            assert!(CONFIG.contains(setting), "{setting}");
            let changed = CONFIG.replacen(setting, other, 1);
            assert_ne!(config_hash(&changed), base, "{setting} -> {other}");
        }
        let commented = CONFIG.replace("[documents]", "# Which documents.\n\n[ documents ]");
        assert_eq!(config_hash(&commented), base);
        // The default written out is the same limit.
        let explicit = CONFIG.replace("/*.dl\"]\n", "/*.dl\"]\ntime_limit_seconds = 10\n");
        assert_eq!(config_hash(&explicit), base);
    }

    // @mara verifies REQ-SCAN-HASH
    #[test]
    fn the_release_schema_programs_and_ignore_patterns_change_the_hash() {
        let (config, _) = parse_config(CONFIG.as_bytes());
        let hash = |release, schema: Option<&str>, program: [&str; 2], ignore: (&str, &[&str])| {
            let schema = schema.map(|schema| Hash::of_bytes(schema.as_bytes()));
            let [path, contents] = program;
            let input = ProgramInput::from(contents.as_bytes().to_vec());
            let programs = BTreeMap::from([(path.to_owned(), input)]);
            let (directory, patterns) = ignore;
            let patterns = ignore_patterns(patterns.iter().copied());
            let ignores = patterns.map(|patterns| (directory.to_owned(), patterns));
            let ignores = ignores.into_iter().collect();
            scan_hash_of(release, &config, schema.as_ref(), &programs, &ignores)
        };
        let hashes = [
            hash("1", Some("s"), ["a", "x"], ("", &["p", "q"])),
            hash("2", Some("s"), ["a", "x"], ("", &["p", "q"])),
            hash("1", Some("t"), ["a", "x"], ("", &["p", "q"])),
            hash("1", None, ["a", "x"], ("", &["p", "q"])),
            hash("1", Some("s"), ["a", "y"], ("", &["p", "q"])),
            hash("1", Some("s"), ["b", "x"], ("", &["p", "q"])),
            hash("1", Some("s"), ["a", "x"], ("src", &["p", "q"])),
            // The last pattern that matches decides, so their order counts.
            hash("1", Some("s"), ["a", "x"], ("", &["q", "p"])),
            hash("1", Some("s"), ["a", "x"], ("", &["pq"])),
            hash("1", Some("s"), ["a", "x"], ("", &[])),
        ];
        for (index, hash) in hashes.iter().enumerate() {
            assert!(!hashes[..index].contains(hash), "case {index}");
        }
    }
}
