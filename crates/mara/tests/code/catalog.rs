//! A catalog of a test, for the debug builds that read `MARA_TEST_GRAMMAR_CATALOG`.

use toml::{Table, Value};

use crate::grammar_server::GrammarServer;
use crate::grammars::fixture;

/// Entries of the catalog that Mara ships, their files served by a [`GrammarServer`].
pub struct Catalog(Table);

impl Catalog {
    /// The shipped entries of `languages`, without test queries and replaced checksums. Only the
    /// hosts of their URLs are replaced, by `server`, which serves the fixture grammars there. An
    /// entry with several tags queries keeps the first URL, which gives all of them.
    pub fn new(server: &GrammarServer, languages: &[&str]) -> Catalog {
        let shipped: Table =
            toml::from_str(include_str!("../../src/cli/code/catalog.toml")).unwrap();
        let serve = |url: &Value, contents: Vec<u8>| {
            let url = url.as_str().unwrap();
            let (_, path) = url.split_at(url[8..].find('/').unwrap() + 8);
            server.serve(path, contents);
            Value::from(server.url() + path)
        };
        let mut entries = Table::new();
        for language in languages {
            let grammar = fixture(language);
            let mut entry = shipped["languages"][language].as_table().unwrap().clone();
            entry["wasm"] = serve(&entry["wasm"], grammar.wasm);
            entry["tags"] = vec![serve(&entry["tags"][0], grammar.tags)].into();
            entry.remove("tests");
            entry.remove("superseded");
            entries.insert((*language).to_owned(), entry.into());
        }
        let mut catalog = Table::new();
        catalog.insert("tests".to_owned(), server.url().into());
        catalog.insert("languages".to_owned(), entries.into());
        Catalog(catalog)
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
