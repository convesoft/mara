//! The fixture grammars of `tests/fixtures/grammars`, and each step that gives a project one of
//! them: declare its language, cache its files as `code add` stores them, and pin them.

#![allow(dead_code, reason = "each suite takes the steps that it needs")]

use std::fs;
use std::path::{Path, PathBuf};

use mara_engine::hash::Hash;

/// Where the tags query of a fixture grammar is.
#[derive(Clone, Copy)]
enum Tags {
    /// Beside the module, from the grammar's release.
    Release,
    /// Mara's own in `queries/`, for a grammar whose release has none or lacks declarations.
    Own,
}
use Tags::{Own, Release};

/// A fixture grammar: its language, version, module in the directory of the language, tags query and
/// comment prefixes.
type Row = (
    &'static str,
    &'static str,
    &'static str,
    Tags,
    &'static [&'static str],
);

/// Every fixture grammar. The comment prefixes are those of the catalog. Rust also has `*`, for the
/// markers in block comments.
#[rustfmt::skip]
const GRAMMARS: &[Row] = &[
    ("apex", "3.0.2", "tree-sitter-apex.wasm", Own, &["//", "*"]),
    ("blood", "0.0.28", "tree-sitter-blood.wasm", Own, &["//", "///"]),
    ("css", "0.25.0", "tree-sitter-css.wasm", Own, &["/*", "/**", "*"]),
    ("go", "0.25.0", "tree-sitter-go.wasm", Release, &["//"]),
    ("html", "0.23.2", "tree-sitter-html.wasm", Own, &["<!--"]),
    ("javascript", "0.25.0", "tree-sitter-javascript.wasm", Release, &["//", "*"]),
    ("lean", "0.1.0-f5ff94e", "tree-sitter-lean-lazy.wasm", Own, &["--"]),
    ("postgres", "19.0.0", "tree-sitter-postgres.wasm", Own, &["--", "*"]),
    ("python", "0.25.0", "tree-sitter-python.wasm", Release, &["#"]),
    ("rust", "0.24.2", "tree-sitter-rust.wasm", Release, &["//", "///", "*"]),
    ("shell", "0.25.1", "tree-sitter-bash.wasm", Own, &["#"]),
    ("typescript", "0.23.2", "tree-sitter-typescript.wasm", Release, &["//", "*"]),
    ("yaml", "0.7.2", "tree-sitter-yaml.wasm", Own, &["#"]),
];

/// The commit that a test pins a test query to, which no test fetches.
pub const COMMIT: &str = "0000000000000000000000000000000000000000";

fn row(language: &str) -> &'static Row {
    let row = GRAMMARS.iter().find(|(name, ..)| *name == language);
    row.unwrap_or_else(|| panic!("no fixture grammar for {language}"))
}

/// The version of the fixture grammar of `language`.
pub fn version(language: &str) -> &'static str {
    row(language).1
}

/// A grammar's files. A test that needs other contents replaces them in a [`fixture`].
pub struct Grammar {
    pub language: &'static str,
    pub version: &'static str,
    pub wasm: Vec<u8>,
    pub tags: Vec<u8>,
}

/// The fixture grammar of `language`.
pub fn fixture(language: &str) -> Grammar {
    let &(language, version, file, tags, _) = row(language);
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/grammars")
        .join(language);
    let tags = match tags {
        Release => directory.join("tags.scm"),
        Own => queries(language).join("tags.scm"),
    };
    Grammar {
        language,
        version,
        wasm: fs::read(directory.join(file)).unwrap(),
        tags: fs::read(tags).unwrap(),
    }
}

impl Grammar {
    /// The checksum that pins the files.
    pub fn checksum(&self) -> String {
        format!("blake3:{}", mara::grammar::checksum(&self.wasm, &self.tags))
    }

    /// The configuration line that pins the files.
    pub fn pin(&self) -> String {
        grammar_pin(self.version, &self.checksum(), None)
    }

    /// The directory of the files in the per-user cache below `home`.
    pub fn directory(&self, home: &Path) -> PathBuf {
        home.join(".cache/mara/grammars")
            .join(self.language)
            .join(self.version)
            .join(mara::grammar::checksum(&self.wasm, &self.tags).to_string())
    }

    /// Writes the files to their [`Grammar::directory`], which it returns.
    pub fn cache(&self, home: &Path) -> PathBuf {
        let directory = self.directory(home);
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join(mara::grammar::WASM_FILE), &self.wasm).unwrap();
        fs::write(directory.join(mara::grammar::TAGS_FILE), &self.tags).unwrap();
        directory
    }

    /// Caches the files below `home` and pins them in the project at `root`, which declares the
    /// language. Returns the cache directory and the configuration line of the pin.
    pub fn install(&self, root: &Path, home: &Path) -> (PathBuf, u64) {
        (self.cache(home), pin(root, self.language, &self.pin()))
    }
}

/// The directory of Mara's own queries of `language`.
fn queries(language: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../queries")
        .join(language)
}

/// Mara's test query of `language`.
pub fn test_query(language: &str) -> Vec<u8> {
    fs::read(queries(language).join("tests.scm")).unwrap()
}

/// The checksum that pins a test query with `contents`.
pub fn checksum(contents: &[u8]) -> String {
    format!("blake3:{}", Hash::of_bytes(contents))
}

/// Writes the test `query` of `language` at `commit` to the per-user cache below `home`, and returns
/// its file.
pub fn cache_tests(home: &Path, language: &str, commit: &str, query: &[u8]) -> PathBuf {
    let directory = home
        .join(".cache/mara/tests")
        .join(language)
        .join(commit)
        .join(Hash::of_bytes(query).to_string());
    fs::create_dir_all(&directory).unwrap();
    let file = directory.join(mara::grammar::TESTS_FILE);
    fs::write(&file, query).unwrap();
    file
}

/// Caches Mara's test query of `language` below `home` and pins it at [`COMMIT`] in the project at
/// `root`, which declares the language. Returns its file in the cache.
pub fn install_tests(root: &Path, home: &Path, language: &str) -> PathBuf {
    let query = test_query(language);
    pin(root, language, &tests_pin(COMMIT, &checksum(&query)));
    cache_tests(home, language, COMMIT, &query)
}

/// The configuration line that pins a grammar, of the catalog or of the `repository` given.
pub fn grammar_pin(version: &str, checksum: &str, repository: Option<&str>) -> String {
    let repository = repository.map_or(String::new(), |url| format!(", repository = \"{url}\""));
    format!("grammar = {{ version = \"{version}\", checksum = \"{checksum}\"{repository} }}")
}

/// The configuration line that pins a test query.
pub fn tests_pin(commit: &str, checksum: &str) -> String {
    format!("tests = {{ commit = \"{commit}\", checksum = \"{checksum}\" }}")
}

/// Writes `line` as the first one of the table of `language` in the configuration of the project at
/// `root`, and returns its number.
pub fn pin(root: &Path, language: &str, line: &str) -> u64 {
    let path = root.join(".mara/config.toml");
    let config = fs::read_to_string(&path).unwrap();
    // At the start of a line: the lean template has the header in a comment.
    let header = format!("\n[code.languages.{language}]\n");
    let at = config.find(&header).expect("the language is declared") + header.len();
    let (before, after) = config.split_at(at);
    fs::write(&path, format!("{before}{line}\n{after}")).unwrap();
    before.lines().count() as u64 + 1
}

/// The table that declares `language` for the files `include`, with the grammar's comment prefixes:
/// what `code add` writes, without the pins and, for Rust, with the prefix that [`GRAMMARS`] adds.
pub fn declaration(language: &str, include: &[&str]) -> String {
    let (.., prefixes) = row(language);
    format!(
        "\n[code.languages.{language}]\ninclude = {include:?}\ncomment_prefixes = {prefixes:?}\n"
    )
}

/// Declares `language` for the files `include` at the end of the configuration of the project at
/// `root`: at the basic level until its grammar is pinned.
pub fn declare(root: &Path, language: &str, include: &[&str]) {
    let path = root.join(".mara/config.toml");
    let mut config = fs::read_to_string(&path).unwrap();
    if !config.lines().any(|line| line == "[code]") {
        config += "\n[code]\nformat_version = 1\n";
    }
    fs::write(&path, config + &declaration(language, include)).unwrap();
}
