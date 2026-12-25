//! A catalog of a test, for the debug builds that read `MARA_TEST_GRAMMAR_CATALOG`.

use toml::{Table, Value};

use crate::grammar_server::GrammarServer;
use crate::grammars::fixture;

/// The entries of the catalog that Mara ships, by language.
pub fn entries() -> Table {
    let mut catalog: Table =
        toml::from_str(include_str!("../../src/cli/code/catalog.toml")).unwrap();
    match catalog.remove("languages") {
        Some(Value::Table(entries)) => entries,
        other => panic!("no languages in the catalog: {other:?}"),
    }
}

/// The file of this repository at `path` in `commit`, as a URL of the catalog names it.
pub fn committed(commit: &str, path: &str) -> Vec<u8> {
    let show = std::process::Command::new("git")
        .args(["show", &format!("{commit}:{path}")])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(show.status.success(), "{path}: {show:?}");
    show.stdout
}

/// Entries of the catalog that Mara ships, their files served by a [`GrammarServer`].
pub struct Catalog(Table);

impl Catalog {
    /// The entries of `languages` as Mara ships them, with only the hosts of their URLs replaced, by
    /// `server`. It serves each fixture grammar's module, and its tags query in as many parts as the
    /// entry has URLs for it. `code add` joins them with a line feed. It serves no test query.
    pub fn shipped(server: &GrammarServer, languages: &[&str]) -> Catalog {
        let shipped = entries();
        let path = |url: &Value| {
            let url = url.as_str().unwrap();
            url[url[8..].find('/').unwrap() + 8..].to_owned()
        };
        let local = |url: &Value| Value::from(server.url() + &path(url));
        let mut entries = Table::new();
        for language in languages {
            let grammar = fixture(language);
            let mut entry = shipped[*language].as_table().unwrap().clone();
            server.serve(&path(&entry["wasm"]), grammar.wasm);
            entry["wasm"] = local(&entry["wasm"]);
            let tags = entry["tags"].as_array().unwrap();
            let parts = grammar.tags.splitn(tags.len(), |byte| *byte == b'\n');
            for (url, part) in tags.iter().zip(parts) {
                server.serve(&path(url), part.to_vec());
            }
            entry["tags"] = tags.iter().map(local).collect::<Vec<_>>().into();
            entries.insert((*language).to_owned(), entry.into());
        }
        let mut catalog = Table::new();
        catalog.insert("tests".to_owned(), server.url().into());
        catalog.insert("languages".to_owned(), entries.into());
        Catalog(catalog)
    }

    /// The [`Catalog::shipped`] entries without test queries and replaced checksums, for a test that
    /// gives its own.
    pub fn new(server: &GrammarServer, languages: &[&str]) -> Catalog {
        let mut catalog = Catalog::shipped(server, languages);
        for language in languages {
            let entry = catalog.0["languages"][language].as_table_mut().unwrap();
            entry.remove("tests");
            entry.remove("superseded");
        }
        catalog
    }

    /// Gives the entry of `language` the `value` of `key`.
    pub fn set(&mut self, language: &str, key: &str, value: impl Into<Value>) {
        let entry = self.0["languages"][language].as_table_mut().unwrap();
        entry.insert(key.to_owned(), value.into());
    }

    /// Gives the entry of `language` the test query at `commit` with `checksum`. The server gives it
    /// at [`tests_path`] once the test serves it there.
    pub fn set_tests(&mut self, language: &str, commit: &str, checksum: &str) {
        let pin = [("commit", commit), ("checksum", checksum)];
        let pin: Table = (pin.into_iter())
            .map(|(key, value)| (key.to_owned(), value.into()))
            .collect();
        self.set(language, "tests", pin);
    }

    /// The catalog in a file.
    pub fn write(&self) -> tempfile::NamedTempFile {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), toml::to_string(&self.0).unwrap()).unwrap();
        file
    }
}

/// Where the server of a [`Catalog`] serves the test query of `language` at `commit`.
pub fn tests_path(language: &str, commit: &str) -> String {
    format!("/{commit}/queries/{language}/tests.scm")
}
