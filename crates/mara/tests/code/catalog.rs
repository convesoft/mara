//! A catalog of a test, for the debug builds that read `MARA_TEST_GRAMMAR_CATALOG`.

use toml::{Table, Value};

use crate::grammar_server::GrammarServer;
use crate::grammars::fixture;

/// Entries of the catalog that Mara ships, their files served by a [`GrammarServer`].
pub struct Catalog(Table);

impl Catalog {
    /// The entries of `languages` as Mara ships them, with only the hosts of their URLs replaced, by
    /// `server`. It serves each fixture grammar's module, and its tags query at the entry's first
    /// URL, so an entry with several needs a test that serves the parts.
    pub fn shipped(server: &GrammarServer, languages: &[&str]) -> Catalog {
        let shipped: Table =
            toml::from_str(include_str!("../../src/cli/code/catalog.toml")).unwrap();
        let path = |url: &Value| {
            let url = url.as_str().unwrap();
            url[url[8..].find('/').unwrap() + 8..].to_owned()
        };
        let local = |url: &Value| Value::from(server.url() + &path(url));
        let mut entries = Table::new();
        for language in languages {
            let grammar = fixture(language);
            let mut entry = shipped["languages"][language].as_table().unwrap().clone();
            server.serve(&path(&entry["wasm"]), grammar.wasm);
            entry["wasm"] = local(&entry["wasm"]);
            let tags = entry["tags"].as_array().unwrap();
            server.serve(&path(&tags[0]), grammar.tags);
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
