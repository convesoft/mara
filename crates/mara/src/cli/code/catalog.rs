//! The built-in grammar catalog of `code add` and `code update`: per language, the release it pins, where its two
//! files are fetched from, their checksum, and what declares the language in a configuration that
//! lacks it.
//!
//! The shipped catalog is `catalog.toml`. Debug builds read another catalog from the file that
//! `MARA_TEST_GRAMMAR_CATALOG` names, so that tests fetch from a loopback server of their own.

use mara::hooks::{self, Hook};
use mara_engine::config::{
    CONFIG_PATH, Config, Language, check_repository, is_commit, is_grammar_version,
    is_language_name,
};
use mara_engine::diagnostic::{Diagnostic, Severity};
use mara_engine::hash::Hash;

/// A grammar of the catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub language: String,
    pub version: String,
    /// The URL of its `.wasm` release file.
    pub wasm: String,
    /// The URLs of its tags queries, whose contents joined with a line feed are its `tags.scm`.
    pub tags: Vec<String>,
    /// The checksum of the two files.
    pub checksum: Hash,
    /// The extensions of its files, without the dot: each gives the include pattern `**/*.<ext>`.
    pub extensions: Vec<String>,
    pub comment_prefixes: Vec<String>,
    /// The commit and checksum of Mara's test query for it, if there is one.
    pub tests: Option<(String, Hash)>,
    /// The checksums of the grammars and test queries that earlier catalogs gave.
    pub superseded: Vec<Hash>,
}

/// How a language's pins compare with the catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pins {
    /// The language pins no grammar.
    Unpinned,
    /// `keep_pins` is set.
    Kept,
    /// The grammar is of a given repository.
    Repository,
    /// A pin is neither the catalog's nor an earlier catalog's, and none is outdated.
    Unknown,
    /// Every pin is the catalog's.
    Current,
    /// These pins are of an earlier catalog.
    Outdated { grammar: bool, tests: bool },
}

pub struct Catalog {
    pub entries: Vec<Entry>,
    /// Where Mara's test queries are: `<tests>/<commit>/queries/<language>/tests.scm`.
    #[cfg_attr(
        target_arch = "wasm32",
        expect(dead_code, reason = "only native hosts fetch")
    )]
    pub tests: String,
}

/// The catalog this build ships, in the form [`parse`] reads.
const BUILT_IN: &str = include_str!("catalog.toml");

/// The catalog: the built-in one, or in a debug build the one that `MARA_TEST_GRAMMAR_CATALOG`
/// names. An error is why it cannot be read.
pub fn load() -> Result<Catalog, String> {
    if let Some(path) = hooks::path(Hook::GrammarCatalog) {
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read the test catalog {}: {error}", path.display()))?;
        return parse(&text).map_err(|why| format!("the test catalog {}: {why}", path.display()));
    }
    parse(BUILT_IN).map_err(|why| format!("the built-in grammar catalog: {why}"))
}

/// A catalog: `tests`, and `[languages.<name>]` tables, each with the fields of [`Entry`]
/// (`version`, `wasm`, `tags`, `checksum` as `blake3:<hex>`, `extensions`, `comment_prefixes` and
/// optionally `tests` with its `commit` and `checksum`).
fn parse(text: &str) -> Result<Catalog, String> {
    use mara_engine::config::CHECKSUM_PREFIX;
    use toml::de::{DeTable, DeValue};
    let root = DeTable::parse(text).map_err(|error| error.message().to_owned())?;
    let Some(DeValue::Table(languages)) = root.get_ref().get("languages").map(|v| v.get_ref())
    else {
        return Err("no `[languages]`".to_owned());
    };
    let Some(DeValue::String(tests)) = root.get_ref().get("tests").map(|v| v.get_ref()) else {
        return Err("no text `tests`".to_owned());
    };
    check_repository(tests)?;
    let mut entries = Vec::new();
    for (language, fields) in languages {
        let language = language.get_ref().to_string();
        let DeValue::Table(fields) = fields.get_ref() else {
            return Err(format!("`{language}` is no table"));
        };
        let text_of = |fields: &DeTable, key: &str| match fields.get(key).map(|v| v.get_ref()) {
            Some(DeValue::String(text)) => Ok(text.to_string()),
            _ => Err(format!("`{language}` has no text `{key}`")),
        };
        let text = |key: &str| text_of(fields, key);
        let checksum_of = |fields: &DeTable| {
            (text_of(fields, "checksum")?.strip_prefix(CHECKSUM_PREFIX))
                .and_then(Hash::from_hex)
                .ok_or(format!("`{language}` has no checksum `blake3:<hex>`"))
        };
        let list = |key: &str| -> Result<Vec<String>, String> {
            let Some(DeValue::Array(values)) = fields.get(key).map(|v| v.get_ref()) else {
                return Err(format!("`{language}` has no list `{key}`"));
            };
            (values.iter())
                .map(|value| match value.get_ref() {
                    DeValue::String(text) => Ok(text.to_string()),
                    _ => Err(format!("`{language}.{key}` holds no text")),
                })
                .collect()
        };
        let superseded = match fields.contains_key("superseded") {
            false => Vec::new(),
            true => (list("superseded")?.iter())
                .map(|text| text.strip_prefix(CHECKSUM_PREFIX).and_then(Hash::from_hex))
                .collect::<Option<_>>()
                .ok_or(format!("`{language}.superseded` holds no `blake3:<hex>`"))?,
        };
        let own = match fields.get("tests").map(|v| v.get_ref()) {
            None => None,
            Some(DeValue::Table(tests)) => Some((text_of(tests, "commit")?, checksum_of(tests)?)),
            Some(_) => return Err(format!("`{language}.tests` is no table")),
        };
        let entry = Entry {
            version: text("version")?,
            wasm: text("wasm")?,
            tags: list("tags")?,
            checksum: checksum_of(fields)?,
            extensions: list("extensions")?,
            comment_prefixes: list("comment_prefixes")?,
            tests: own,
            superseded,
            language,
        };
        check(&entry)?;
        entries.push(entry);
    }
    Ok(Catalog {
        entries,
        tests: tests.trim_end_matches('/').to_owned(),
    })
}

/// What every entry holds, built in or not.
fn check(entry: &Entry) -> Result<(), String> {
    let language = &entry.language;
    let valid = is_language_name(language)
        && is_grammar_version(&entry.version)
        && (entry.tests.iter()).all(|(commit, _)| is_commit(commit))
        && !entry.superseded.contains(&entry.checksum)
        && (entry.tests.iter()).all(|(_, checksum)| !entry.superseded.contains(checksum))
        && !entry.tags.is_empty()
        && !entry.extensions.is_empty()
        && (entry.extensions.iter()).all(|e| !e.is_empty() && e.chars().all(char::is_alphanumeric))
        && !entry.comment_prefixes.is_empty();
    if !valid {
        return Err(format!("`{language}` is no valid entry"));
    }
    check_repository(&entry.wasm)?;
    entry.tags.iter().try_for_each(|url| check_repository(url))
}

impl Catalog {
    pub fn find(&self, language: &str) -> Option<&Entry> {
        (self.entries.iter()).find(|entry| entry.language == language)
    }

    /// How the pins of `language` compare. A pin that this catalog does not know may be of a later
    /// Mara, so it is not outdated, and neither is a test query beside a grammar that it does not
    /// know.
    pub fn pins(&self, language: &Language) -> Pins {
        let Some(grammar) = &language.grammar else {
            return Pins::Unpinned;
        };
        if language.keep_pins {
            return Pins::Kept;
        }
        if grammar.repository.is_some() {
            return Pins::Repository;
        }
        let Some(entry) = self.find(&language.name) else {
            return Pins::Unknown;
        };
        let old = |checksum: Hash| entry.superseded.contains(&checksum);
        let old_grammar = old(grammar.checksum);
        if !old_grammar && grammar.checksum != entry.checksum {
            return Pins::Unknown;
        }
        let (old_tests, known_tests) = match (&language.tests, &entry.tests) {
            (None, _) => (false, true),
            (Some(_), None) => (false, false),
            (Some(pin), Some((_, checksum))) => (old(pin.checksum), pin.checksum == *checksum),
        };
        match (old_grammar, old_tests) {
            (false, false) if known_tests => Pins::Current,
            (false, false) => Pins::Unknown,
            (grammar, tests) => Pins::Outdated { grammar, tests },
        }
    }
}

// @mara implements REQ-WARN-OUTDATED-PIN
/// A warning at each pin of `config` that the catalog has replaced, or an error at the first pin
/// when the catalog cannot be read.
pub fn outdated(config: &Config) -> Vec<Diagnostic> {
    let mut pins = config.code.iter().filter_map(|l| l.grammar.as_ref());
    let Some(first) = pins.next() else {
        return Vec::new();
    };
    let catalog = match load() {
        Ok(catalog) => catalog,
        Err(why) => {
            return vec![Diagnostic::error("io-error", CONFIG_PATH, first.line, why)];
        }
    };
    let mut warnings = Vec::new();
    for language in &config.code {
        let Pins::Outdated { grammar, tests } = catalog.pins(language) else {
            continue;
        };
        let name = &language.name;
        let mut warn = |what: String, line: usize| {
            let message = format!(
                "{what}, which this Mara's catalog has replaced: run `mara code update {name}`, or set \
                 `keep_pins = true` in `[code.languages.{name}]` to keep it"
            );
            warnings.push(Diagnostic {
                severity: Severity::Warning,
                ..Diagnostic::error("outdated-pin", CONFIG_PATH, line, message)
            });
        };
        if let Some(pin) = language.grammar.as_ref().filter(|_| grammar) {
            warn(
                format!("`{name}` pins the grammar {}", pin.version),
                pin.line,
            );
        }
        if let Some(pin) = language.tests.as_ref().filter(|_| tests) {
            let what = format!("`{name}` pins the test query of commit {}", pin.commit);
            warn(what, pin.line);
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_built_in_catalog_and_refuses_invalid_entries() {
        assert!(parse(BUILT_IN).is_ok());
        let hex = "ab".repeat(32);
        let entry = |wasm: &str| {
            format!(
                "tests = \"https://example.com/q/\"\n[languages.rust]\nversion = \"0.24.2\"\nwasm = \"{wasm}\"\n\
                 tags = [\"https://example.com/tags.scm\"]\nchecksum = \"blake3:{hex}\"\n\
                 extensions = [\"rs\"]\ncomment_prefixes = [\"//\"]\n"
            )
        };
        let catalog = parse(&entry("https://example.com/r.wasm")).unwrap();
        let rust = catalog.find("rust").unwrap();
        assert_eq!(catalog.tests, "https://example.com/q");
        assert_eq!(rust.checksum, Hash::from_hex(&hex).unwrap());
        assert_eq!(rust.tests, None);
        let tests = |commit: &str| {
            let pin = format!("tests = {{ commit = \"{commit}\", checksum = \"blake3:{hex}\" }}\n");
            parse(&(entry("https://example.com/r.wasm") + &pin))
        };
        let commit = "0a".repeat(20);
        let found = tests(&commit).unwrap().entries.remove(0).tests;
        assert_eq!(found, Some((commit, rust.checksum)));
        assert!(tests("main").is_err());
        assert!(parse(&entry("http://example.com/r.wasm")).is_err());
        assert!(parse(&entry("https://example.com/r.wasm").replace("rs\"]", "\"]")).is_err());
        let tags = |tags: &str| {
            let old = "[\"https://example.com/tags.scm\"]";
            parse(&entry("https://example.com/r.wasm").replace(old, tags))
        };
        let two = tags("[\"https://example.com/a\", \"https://example.com/b\"]").unwrap();
        let urls = ["https://example.com/a", "https://example.com/b"];
        assert_eq!(two.find("rust").unwrap().tags, urls);
        assert!(tags("[]").is_err());
        assert!(tags("[\"https://example.com/a\", \"http://example.com/b\"]").is_err());
    }

    /// Each query is fetched as one file, so the JavaScript one and its copies cannot share their
    /// patterns. Give each copy the sentence about the other queries in its head comment and the
    /// titles that only its grammar has. Every other line is JavaScript's.
    #[test]
    fn copies_of_the_javascript_test_query_add_only_their_own_titles() {
        let read = |language: &str| {
            let queries = concat!(env!("CARGO_MANIFEST_DIR"), "/../../queries");
            std::fs::read_to_string(format!("{queries}/{language}/tests.scm")).unwrap()
        };
        let javascript = read("javascript");
        let note = "The TypeScript query has\n\
                    ; the same patterns, with more expressions as titles.\n";
        assert!(javascript.contains(note), "queries/javascript: {note}");
        let copies: &[(&str, &str, &[&str])] = &[(
            "typescript",
            "The JavaScript query has\n\
             ; the same patterns, without the expressions that only TypeScript has.\n",
            &[
                "(as_expression)",
                "(non_null_expression)",
                "(satisfies_expression)",
                "(type_assertion)",
            ],
        )];
        for &(language, own_note, own_titles) in copies {
            for title in own_titles {
                assert!(!javascript.contains(title), "queries/javascript: {title}");
            }
            // The own titles end each list of expressions.
            let end = "\n      ] @";
            let titles: String = own_titles
                .iter()
                .map(|title| format!("\n        {title}"))
                .collect();
            let expected = javascript
                .replace(note, own_note)
                .replace(end, &(titles + end));
            let query = read(language);
            for (line, (found, expected)) in query.split('\n').zip(expected.split('\n')).enumerate()
            {
                assert_eq!(found, expected, "queries/{language}/tests.scm:{}", line + 1);
            }
            assert_eq!(query.len(), expected.len(), "queries/{language}/tests.scm");
        }
    }
}
