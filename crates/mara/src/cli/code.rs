//! `code add` and `code update`: REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-UPDATE-OUTDATED-PINS in
//! `docs/code.mara.md`.
//!
//! `code add` fetches a grammar's `.wasm` and `tags.scm` from the built-in catalog or from a given
//! repository, and Mara's test query for its language, checks them against the checksum it knows, stores them in the per-user cache and
//! pins them in the configuration through the write procedure. `code update` does so for the pins
//! that the catalog has replaced. The client runs both itself: no daemon and no MCP tool serves
//! them, and they read no document or code file.

mod fetch;
mod pin;

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use mara::grammar::{self, TAGS_FILE, TESTS_FILE, WASM_FILE};
use mara::write::{self, Basis, FileWrite, WriteLock};
use mara_engine::config::{
    CHECKSUM_PREFIX, COMMIT_FORM, CONFIG_PATH, Config, GrammarPin, Language, TestsPin,
    check_repository, is_commit, is_grammar_version, is_language_name, parse_config, repository,
};
use mara_engine::diagnostic::Severity;
use mara_engine::hash::Hash;
use mara_engine::json::Object;
use tree_sitter::wasmtime;

use super::{
    Args, Argument, Context, FORMAT_VERSION, Failure, Kind, Operation, Opt, Response, Run, SUCCESS,
    catalog,
};

pub const ADD: Operation = Operation {
    words: &["code", "add"],
    summary: "Fetches a language's tree-sitter grammar from the built-in catalog or a given \
              repository, and Mara's query for its tests, checks their checksums, caches them for \
              this user and pins them in the configuration.",
    arguments: &[Argument {
        name: "language",
        help: "The code language, as `[code.languages.<language>]` names it.",
    }],
    options: &[REPOSITORY, VERSION, TESTS],
    run: Run::Command(code_add),
};

pub const UPDATE: Operation = Operation {
    words: &["code", "update"],
    summary: "Moves each grammar and test query pin that this Mara's catalog has replaced to the \
              catalog's, for one language or all, and caches the files for this user.",
    arguments: &[Argument {
        name: "language?",
        help: "The code language, as `[code.languages.<language>]` names it; all when left out.",
    }],
    options: &[],
    run: Run::Command(code_update),
};

/// `--repository <url>`: a grammar repository instead of the catalog, trusted on first use.
const REPOSITORY: Opt = Opt {
    name: "repository",
    value: "url",
    help: "The repository to fetch from instead of the catalog: `<url>/<language>/<version>/` \
           holds `grammar.wasm` and `tags.scm`. An `https://` URL, or `http://` to a loopback \
           address. Needs `--version`.",
    repeatable: false,
    required: false,
    kind: Kind::Text,
    check: check_repository,
};

/// `--version <version>`: the release of a given repository.
const VERSION: Opt = Opt {
    name: "version",
    value: "version",
    help: "The release to fetch from `--repository`.",
    repeatable: false,
    required: false,
    kind: Kind::Text,
    check: |value| match is_grammar_version(value) {
        true => Ok(()),
        false => Err(format!(
            "`{value}` is no grammar version: letters, digits, `.`, `-`, `_` and `+`, not \
             starting with `.`"
        )),
    },
};

/// `--tests <commit>`: the commit of Mara's repository to take the test query from, trusted on
/// first use unless a pin or the catalog has it.
const TESTS: Opt = Opt {
    name: "tests",
    value: "commit",
    help: "The commit of Mara's repository, as a whole hash, to take its test query from instead \
           of the pinned one or the catalog's.",
    repeatable: false,
    required: false,
    kind: Kind::Text,
    check: |value| match is_commit(value) {
        true => Ok(()),
        false => Err(format!("{COMMIT_FORM}: `{value}`")),
    },
};

/// No grammar source: neither the catalog nor a repository names the grammar to fetch, or no
/// one declares its language.
const UNKNOWN_GRAMMAR: &str = "unknown-grammar";
/// A file could not be fetched, or is no WebAssembly module.
const FETCH_FAILED: &str = "fetch-failed";
/// The fetched files do not have the checksum that the catalog or the pin gives.
const CHECKSUM_MISMATCH: &str = "checksum-mismatch";

/// Where a grammar's files come from.
struct Source {
    wasm: String,
    /// The URLs of the parts of its `tags.scm`.
    tags: Vec<String>,
    version: String,
    /// The repository to pin: `None` for the catalog.
    repository: Option<String>,
    /// The checksum the files must have, unless trusted on first use.
    expected: Option<Hash>,
    /// For a message: where the files come from.
    shown: String,
}

impl Source {
    fn repository(url: &str, language: &str, version: &str, expected: Option<Hash>) -> Source {
        let base = format!("{}/{language}/{version}", url.trim_end_matches('/'));
        Source {
            wasm: format!("{base}/{WASM_FILE}"),
            tags: vec![format!("{base}/{TAGS_FILE}")],
            version: version.to_owned(),
            repository: Some(url.to_owned()),
            expected,
            shown: url.to_owned(),
        }
    }

    fn catalog(entry: &catalog::Entry) -> Source {
        Source {
            wasm: entry.wasm.clone(),
            tags: entry.tags.clone(),
            version: entry.version.clone(),
            repository: None,
            expected: Some(entry.checksum),
            shown: "the built-in catalog".to_owned(),
        }
    }
}

/// Where a language's test query comes from.
struct TestsSource {
    url: String,
    commit: String,
    /// The checksum it must have and what gives it, unless trusted on first use.
    expected: Option<(Hash, &'static str)>,
}

impl TestsSource {
    /// The commit given, else the pinned one, else the catalog's for a grammar of the catalog.
    /// `None` when none of them names one, as for a given repository, whose `tags.scm` can find
    /// tests itself.
    fn find(
        language: &str,
        given: Option<&str>,
        pinned: Option<&TestsPin>,
        catalog: &catalog::Catalog,
        grammar: &Source,
    ) -> Option<TestsSource> {
        let own = catalog
            .find(language)
            .and_then(|entry| entry.tests.as_ref());
        let commit = given.or(pinned.map(|pin| pin.commit.as_str())).or(own
            .filter(|_| grammar.repository.is_none())
            .map(|(commit, _)| commit.as_str()))?;
        let pin = pinned.filter(|pin| pin.commit == commit);
        let own = own.filter(|(known, _)| known == commit);
        Some(TestsSource {
            url: format!("{}/{commit}/queries/{language}/{TESTS_FILE}", catalog.tests),
            commit: commit.to_owned(),
            expected: match (pin, own) {
                (Some(pin), _) => Some((pin.checksum, "the configuration pins")),
                (None, Some((_, checksum))) => Some((*checksum, "the built-in catalog gives")),
                (None, None) => None,
            },
        })
    }

    fn pin(&self, checksum: Hash) -> TestsPin {
        TestsPin {
            commit: self.commit.clone(),
            checksum,
            line: 0,
        }
    }

    /// The checksum of the query, and whether it was fetched because the cache below `cache` does
    /// not hold it with the checksum it must have.
    fn store(&self, cache: &Path, language: &str) -> Result<(Hash, bool), Failure> {
        let file =
            |checksum| grammar::tests_dir(cache, language, &self.pin(checksum)).join(TESTS_FILE);
        if let Some((expected, _)) = self.expected
            && fs::read(file(expected)).is_ok_and(|tests| Hash::of_bytes(&tests) == expected)
        {
            return Ok((expected, false));
        }
        let tests = get(&self.url)?;
        let checksum = Hash::of_bytes(&tests);
        if let Some((expected, giver)) = self.expected
            && expected != checksum
        {
            return Err(Failure::new(
                CHECKSUM_MISMATCH,
                format!(
                    "the {language} test query of commit {} from {} has the checksum \
                     {CHECKSUM_PREFIX}{checksum}, not {CHECKSUM_PREFIX}{expected} as {giver}; \
                     nothing was written",
                    self.commit, self.url
                ),
            ));
        }
        let directory = grammar::tests_dir(cache, language, &self.pin(checksum));
        store(&directory, &[(TESTS_FILE, &tests)])?;
        Ok((checksum, true))
    }
}

// @mara implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD
fn code_add(context: &mut Context, args: &Args) -> Result<Response, Failure> {
    let language = args.argument(0);
    check_language(language)?;
    let given = match (args.value(REPOSITORY.name), args.value(VERSION.name)) {
        (Some(url), Some(version)) => {
            let url = repository(url)
                .expect("checked before the operation ran")
                .url;
            Some((url, version))
        }
        (None, None) => None,
        (Some(_), None) => {
            return Err(Failure::rejected(
                "`--repository` needs `--version`: the release to fetch".to_owned(),
            ));
        }
        (None, Some(_)) => {
            return Err(Failure::rejected(
                "`--version` needs `--repository`: the catalog fixes each grammar's version"
                    .to_owned(),
            ));
        }
    };
    let root = context.root()?;
    let lock = WriteLock::take(&root)?;
    let (text, config, basis) = configuration(&lock, context)?;
    let catalog = catalog::load().map_err(|why| Failure::new("io-error", why))?;
    let entry = catalog.find(language);
    let declared = config.code.iter().find(|known| known.name == language);
    let pinned = declared.and_then(|known| known.grammar.as_ref());
    let pinned_tests = declared.and_then(|known| known.tests.as_ref());
    let given = given
        .as_ref()
        .map(|(url, version)| (url.as_str(), *version));
    let source = source(language, given, pinned, entry, declared.is_some())?;
    let mut tests = TestsSource::find(
        language,
        args.value(TESTS.name),
        pinned_tests,
        &catalog,
        &source,
    );
    let declaration = match (declared, entry) {
        (Some(_), _) => None,
        (None, Some(entry)) => Some(pin::Declaration {
            include: (entry.extensions.iter())
                .map(|extension| format!("**/*.{extension}"))
                .collect(),
            comment_prefixes: &entry.comment_prefixes,
        }),
        (None, None) => {
            return Err(Failure::new(
                UNKNOWN_GRAMMAR,
                format!(
                    "the configuration does not declare `{language}`, and the built-in catalog \
                     has no grammar for it to declare it with: add `[code.languages.{language}]` \
                     with its `include` and `comment_prefixes` to {CONFIG_PATH}, then run this \
                     again"
                ),
            ));
        }
    };
    // Every check of the configuration comes before a connection: the edit is planned with the
    // checksum the files must have, or a stand-in when they are trusted on first use.
    let unchanged = |checksum: Hash| {
        pinned.is_some_and(|known| {
            (&known.version, known.checksum, &known.repository)
                == (&source.version, checksum, &source.repository)
        })
    };
    let unchanged_tests = |pin: Option<&TestsPin>| {
        pin.is_none_or(|pin| {
            pinned_tests
                .is_some_and(|known| (&known.commit, known.checksum) == (&pin.commit, pin.checksum))
        })
    };
    let plan = |checksum: Hash, tests: Option<&TestsPin>| {
        let pin = GrammarPin {
            version: source.version.clone(),
            checksum,
            repository: source.repository.clone(),
            line: 0,
        };
        let pins = pin::Pins {
            grammar: (!unchanged(checksum)).then_some(&pin),
            tests: tests.filter(|_| !unchanged_tests(tests)),
        };
        pin::pinned(&text, language, pins, declaration.clone())
    };
    let stand_in = Hash::of_bytes(b"");
    let planned = source.expected.unwrap_or(stand_in);
    let planned_tests = (tests.as_ref())
        .map(|tests| tests.pin(tests.expected.map_or(stand_in, |(checksum, _)| checksum)));
    let mut unpinned = None;
    if (!unchanged(planned) || !unchanged_tests(planned_tests.as_ref()))
        && let Err(why) = plan(planned, planned_tests.as_ref())
    {
        // The grammar is pinned in a form that cannot be edited in place, and nobody asked for a
        // test query: the grammar is fetched without one.
        if !unchanged(planned) || args.value(TESTS.name).is_some() {
            return Err(Failure::new(
                "unreadable-edit",
                format!("{why}; nothing was written or fetched"),
            ));
        }
        tests = None;
        unpinned = Some(why);
    }
    let cache = cache()?;
    let (checksum, fetched) = store_grammar(&cache, language, &source)?;
    let pin = GrammarPin {
        version: source.version.clone(),
        checksum,
        repository: source.repository.clone(),
        line: 0,
    };
    // A refusal from here on leaves the project's files as they were; the cache keeps the files
    // that matched their checksum.
    let stored = match fetched {
        true => vec![grammar::grammar_dir(&cache, language, &pin)],
        false => Vec::new(),
    };
    let kept = |failure| kept(failure, &stored);
    let (tests, fetched_tests) = match &tests {
        Some(tests) => {
            let (checksum, fetched) = tests.store(&cache, language).map_err(kept)?;
            (Some(tests.pin(checksum)), fetched)
        }
        None => (None, false),
    };
    let changed = !unchanged(checksum) || !unchanged_tests(tests.as_ref());
    if changed {
        let contents = plan(checksum, tests.as_ref()).map_err(|why| {
            kept(Failure::new(
                "unreadable-edit",
                format!("{why}; {CONFIG_PATH} was not written"),
            ))
        })?;
        let edit = FileWrite {
            path: CONFIG_PATH.to_owned(),
            basis,
            contents: contents.into_bytes(),
        };
        write::apply(&lock, &[edit], context.work).map_err(|error| kept(error.into()))?;
    }
    let mut response = respond(
        language,
        &pin,
        tests.as_ref(),
        &source.shown,
        (fetched, fetched_tests),
        changed,
    );
    if let Some(why) = unpinned {
        (response.human).push_str(&format!("no test query was pinned: {why}\n"));
    }
    Ok(response)
}

/// What `code update` does with one language.
struct Update<'c> {
    language: &'c Language,
    pins: catalog::Pins,
    /// The catalog's grammar, in place of an outdated one, with its checksum and whether it was
    /// fetched.
    grammar: Option<(Source, GrammarPin, bool)>,
    /// The catalog's test query, likewise.
    tests: Option<(TestsSource, TestsPin, bool)>,
}

// @mara implements REQ-UPDATE-OUTDATED-PINS
fn code_update(context: &mut Context, args: &Args) -> Result<Response, Failure> {
    let only = args.arguments().first().map(String::as_str);
    if let Some(language) = only {
        check_language(language)?;
    }
    let root = context.root()?;
    let lock = WriteLock::take(&root)?;
    let (text, config, basis) = configuration(&lock, context)?;
    let catalog = catalog::load().map_err(|why| Failure::new("io-error", why))?;
    let languages: Vec<&Language> = (config.code.iter())
        .filter(|language| only.is_none_or(|name| language.name == name))
        .collect();
    if let (Some(name), true) = (only, languages.is_empty()) {
        return Err(Failure::new(
            UNKNOWN_GRAMMAR,
            format!(
                "the configuration does not declare `{name}`, so it has no pin to update; \
                 `mara code add` pins a new language"
            ),
        ));
    }
    // The whole edit is planned before a connection, with the checksums of the catalog.
    let mut edited = text.clone();
    let mut updates = Vec::new();
    for language in languages {
        let name = &language.name;
        let pins = catalog.pins(language);
        let mut update = Update {
            language,
            pins,
            grammar: None,
            tests: None,
        };
        if let catalog::Pins::Outdated { grammar, tests } = pins {
            let entry = catalog
                .find(name)
                .expect("the catalog has replaced its pins");
            let source = Source::catalog(entry);
            if let Some((commit, checksum)) = entry.tests.as_ref().filter(|_| tests) {
                let source =
                    TestsSource::find(name, Some(commit.as_str()), None, &catalog, &source)
                        .expect("a commit is given");
                let pin = source.pin(*checksum);
                update.tests = Some((source, pin, false));
            }
            if grammar {
                let pin = GrammarPin {
                    version: entry.version.clone(),
                    checksum: entry.checksum,
                    repository: None,
                    line: 0,
                };
                update.grammar = Some((source, pin, false));
            }
            let pins = pin::Pins {
                grammar: update.grammar.as_ref().map(|(_, pin, _)| pin),
                tests: update.tests.as_ref().map(|(_, pin, _)| pin),
            };
            edited = pin::pinned(&edited, name, pins, None).map_err(|why| {
                Failure::new(
                    "unreadable-edit",
                    format!("{why}; nothing was written or fetched"),
                )
            })?;
        }
        updates.push(update);
    }
    let changed = edited != text;
    if changed {
        let cache = cache()?;
        let mut stored = Vec::new();
        for update in &mut updates {
            let name = &update.language.name;
            if let Some((source, pin, fetched)) = &mut update.grammar {
                *fetched = store_grammar(&cache, name, source)
                    .map_err(|failure| kept(failure, &stored))?
                    .1;
                if *fetched {
                    stored.push(grammar::grammar_dir(&cache, name, pin));
                }
            }
            if let Some((source, pin, fetched)) = &mut update.tests {
                *fetched = (source.store(&cache, name))
                    .map_err(|failure| kept(failure, &stored))?
                    .1;
                if *fetched {
                    stored.push(grammar::tests_dir(&cache, name, pin));
                }
            }
        }
        let edit = FileWrite {
            path: CONFIG_PATH.to_owned(),
            basis,
            contents: edited.into_bytes(),
        };
        write::apply(&lock, &[edit], context.work).map_err(|error| kept(error.into(), &stored))?;
    }
    Ok(updated(&updates, changed))
}

/// `{"format_version":1,"languages":[{"language","state","grammar","tests"}],"pinned"}`, and a line
/// for each language. `grammar` and `tests` are `null` or the `old` and `new` pin and `fetched`.
fn updated(updates: &[Update], changed: bool) -> Response {
    let mut json = String::new();
    let mut human = String::new();
    let mut object = Object::new(&mut json);
    object.number("format_version", FORMAT_VERSION);
    let languages = object.key("languages");
    languages.push('[');
    for (at, update) in updates.iter().enumerate() {
        let name = &update.language.name;
        let (state, why) = match update.pins {
            catalog::Pins::Outdated { .. } => ("updated", ""),
            catalog::Pins::Current => ("current", "up to date"),
            catalog::Pins::Kept => ("kept", "left as it is, because `keep_pins` is set"),
            catalog::Pins::Repository => (
                "repository",
                "left as it is, because its grammar is of a given repository",
            ),
            catalog::Pins::Unknown => (
                "unknown",
                "left as it is, because this Mara's catalog does not know its pins: a later Mara \
                 or `--tests` can have set them",
            ),
            catalog::Pins::Unpinned => (
                "unpinned",
                "without a pin: `mara code add` pins its grammar",
            ),
        };
        if at > 0 {
            languages.push(',');
        }
        let mut entry = Object::new(languages);
        entry.string("language", name);
        entry.string("state", state);
        let mut line = Vec::new();
        match (&update.grammar, &update.language.grammar) {
            (Some((_, new, fetched)), Some(old)) => {
                let side = |pin: &GrammarPin| (pin.version.clone(), pin.checksum);
                change(
                    entry.key("grammar"),
                    "version",
                    [side(old), side(new)],
                    *fetched,
                );
                line.push(format!("grammar {} -> {}", old.version, new.version));
            }
            _ => entry.optional_string("grammar", None),
        }
        match (&update.tests, &update.language.tests) {
            (Some((_, new, fetched)), Some(old)) => {
                let side = |pin: &TestsPin| (pin.commit.clone(), pin.checksum);
                change(
                    entry.key("tests"),
                    "commit",
                    [side(old), side(new)],
                    *fetched,
                );
                line.push(format!("test query {} -> {}", old.commit, new.commit));
            }
            _ => entry.optional_string("tests", None),
        }
        entry.end();
        let line = match line.is_empty() {
            true => why.to_owned(),
            false => line.join(", "),
        };
        human.push_str(&format!("{name}: {line}\n"));
    }
    languages.push(']');
    object.bool("pinned", changed);
    object.end();
    if updates.is_empty() {
        human.push_str("the configuration declares no code language\n");
    } else if changed {
        human.push_str(&format!("pinned in {CONFIG_PATH}\n"));
    }
    Response {
        json,
        human,
        status: SUCCESS,
    }
}

/// `{"old","new","fetched"}`: the two pins, each its `name` (`version` or `commit`) and checksum.
fn change(out: &mut String, name: &str, pins: [(String, Hash); 2], fetched: bool) {
    let mut object = Object::new(out);
    for (key, (value, checksum)) in ["old", "new"].into_iter().zip(pins) {
        let mut pin = Object::new(object.key(key));
        pin.string(name, &value);
        pin.string("checksum", &format!("{CHECKSUM_PREFIX}{checksum}"));
        pin.end();
    }
    object.bool("fetched", fetched);
    object.end();
}

fn check_language(name: &str) -> Result<(), Failure> {
    match is_language_name(name) {
        true => Ok(()),
        false => Err(Failure::rejected(format!(
            "`{name}` is no language name: lowercase ASCII letters and digits in parts joined by \
             single `_` or `-`"
        ))),
    }
}

/// The text of the configuration, which has no error, what it declares, and the basis of its edit.
fn configuration(
    lock: &WriteLock,
    context: &mut Context,
) -> Result<(String, Config, Basis), Failure> {
    let (bytes, basis) = Basis::read(lock, CONFIG_PATH, context.work)?;
    let Some(bytes) = bytes else {
        let message = format!("{CONFIG_PATH} is gone");
        return Err(Failure::new("changed-file", message));
    };
    let (config, problems) = parse_config(&bytes);
    let errors: Vec<_> = (problems.into_iter())
        .filter(|problem| problem.severity == Severity::Error)
        .collect();
    if !errors.is_empty() {
        return Err(Failure {
            diagnostics: errors,
            ..Failure::new(
                "invalid-project",
                format!("{CONFIG_PATH} has errors: fix them before pinning a grammar"),
            )
        });
    }
    let text = String::from_utf8(bytes)
        .map_err(|_| Failure::new("invalid-utf8", format!("{CONFIG_PATH} is not UTF-8")))?;
    Ok((text, config, basis))
}

/// The directory of the per-user cache.
fn cache() -> Result<PathBuf, Failure> {
    grammar::cache_root().ok_or_else(|| {
        let message = "the environment names no home directory for the grammar cache: set HOME";
        Failure::new("io-error", message.to_owned())
    })
}

/// `failure`, which left the project's files as they were, naming the cache directories `stored`
/// that keep verified files.
fn kept(mut failure: Failure, stored: &[PathBuf]) -> Failure {
    if stored.is_empty() {
        return failure;
    }
    let directories: Vec<_> = (stored.iter())
        .map(|directory| directory.display().to_string())
        .collect();
    let note = format!(
        "; the per-user grammar cache keeps the verified files in {}",
        directories.join(", ")
    );
    let messages =
        (failure.diagnostics.iter_mut().map(|d| &mut d.message)).chain([&mut failure.message]);
    for message in messages {
        *message = message.replace("nothing was written", "no project file was written");
        message.push_str(&note);
    }
    failure
}

/// The checksum of the grammar of `source`, and whether it was fetched because the cache below
/// `cache` does not hold it with the checksum it must have.
fn store_grammar(cache: &Path, language: &str, source: &Source) -> Result<(Hash, bool), Failure> {
    let cached = source.expected.filter(|checksum| {
        let pin = GrammarPin {
            version: source.version.clone(),
            checksum: *checksum,
            repository: None,
            line: 0,
        };
        let directory = grammar::grammar_dir(cache, language, &pin);
        let files = (
            fs::read(directory.join(WASM_FILE)),
            fs::read(directory.join(TAGS_FILE)),
        );
        matches!(files, (Ok(wasm), Ok(tags)) if grammar::checksum(&wasm, &tags) == *checksum)
    });
    match cached {
        Some(checksum) => Ok((checksum, false)),
        None => Ok((fetch_and_store(cache, language, source)?, true)),
    }
}

/// Where the grammar comes from and the checksum it must have: the repository given, the pin's
/// repository, or the catalog. A given repository and version that the pin holds are checked
/// against it; others are trusted on first use and pinned in its place.
fn source(
    language: &str,
    given: Option<(&str, &str)>,
    pinned: Option<&GrammarPin>,
    entry: Option<&catalog::Entry>,
    declared: bool,
) -> Result<Source, Failure> {
    match (given, pinned) {
        (Some((url, version)), Some(pin))
            if pin.repository.as_deref() == Some(url) && pin.version == version =>
        {
            Ok(Source::repository(
                url,
                language,
                version,
                Some(pin.checksum),
            ))
        }
        (Some((url, version)), _) => Ok(Source::repository(url, language, version, None)),
        (None, Some(pin)) => match (&pin.repository, entry) {
            (Some(url), _) => Ok(Source::repository(
                url,
                language,
                &pin.version,
                Some(pin.checksum),
            )),
            (None, Some(entry))
                if entry.version == pin.version && entry.checksum == pin.checksum =>
            {
                Ok(Source::catalog(entry))
            }
            (None, entry) => {
                let has = match entry {
                    Some(entry) => format!("has {language} {}", entry.version),
                    None => format!("has no grammar for {language}"),
                };
                Err(Failure::new(
                    UNKNOWN_GRAMMAR,
                    format!(
                        "{CONFIG_PATH} pins the {language} grammar {} from the catalog, and this \
                         Mara's catalog {has}: give the repository that serves the pinned \
                         release with `--repository <url> --version {}`, or remove the pin to \
                         pin the catalog's",
                        pin.version, pin.version
                    ),
                ))
            }
        },
        (None, None) => match entry {
            Some(entry) => Ok(Source::catalog(entry)),
            None => {
                let declare = match declared {
                    true => String::new(),
                    false => format!(
                        ", and declare `[code.languages.{language}]` with its `include` and \
                         `comment_prefixes` in {CONFIG_PATH}"
                    ),
                };
                Err(Failure::new(
                    UNKNOWN_GRAMMAR,
                    format!(
                        "the built-in catalog has no grammar for `{language}`: give a repository \
                         with `--repository <url> --version <version>`{declare}"
                    ),
                ))
            }
        },
    }
}

/// The file at `url`.
fn get(url: &str) -> Result<Vec<u8>, Failure> {
    fetch::get(url).map_err(|why| {
        Failure::new(
            FETCH_FAILED,
            format!(
                "cannot fetch {url}: {why}; nothing was written. Check the URL and the \
                 network, and run this again"
            ),
        )
    })
}

/// Fetches the grammar's files from `source`, checks their checksum and stores them in the cache
/// below `cache`: nothing is written before the checksum is checked.
fn fetch_and_store(cache: &Path, language: &str, source: &Source) -> Result<Hash, Failure> {
    let wasm = get(&source.wasm)?;
    // Validated, not compiled or run: a grammar runs only when an operation loads it.
    let engine = wasmtime::Engine::default();
    if let Err(error) = wasmtime::Module::validate(&engine, &wasm) {
        return Err(Failure::new(
            FETCH_FAILED,
            format!(
                "{} is no valid WebAssembly module, so it is no grammar ({error:#}); nothing was \
                 written",
                source.wasm
            ),
        ));
    }
    let tags: Vec<Vec<u8>> = source
        .tags
        .iter()
        .map(|url| get(url))
        .collect::<Result<_, _>>()?;
    let tags = tags.join(&b'\n');
    let checksum = grammar::checksum(&wasm, &tags);
    if let Some(expected) = source.expected
        && expected != checksum
    {
        return Err(Failure::new(
            CHECKSUM_MISMATCH,
            format!(
                "the {language} grammar {} from {} has the checksum {CHECKSUM_PREFIX}{checksum}, \
                 not {CHECKSUM_PREFIX}{expected} as {}; Mara runs no grammar it cannot verify, \
                 so nothing was written",
                source.version,
                source.shown,
                match source.repository {
                    Some(_) => "the configuration pins",
                    None => "the built-in catalog gives",
                }
            ),
        ));
    }
    let pin = GrammarPin {
        version: source.version.clone(),
        checksum,
        repository: None,
        line: 0,
    };
    let directory = grammar::grammar_dir(cache, language, &pin);
    store(&directory, &[(WASM_FILE, &wasm), (TAGS_FILE, &tags)])?;
    Ok(checksum)
}

/// Stores `files` in the cache directory `directory`, each under a temporary name and then
/// renamed: nothing is under its final name before every file is whole.
fn store(directory: &Path, files: &[(&str, &Vec<u8>)]) -> Result<(), Failure> {
    let failed = |error: std::io::Error| {
        Failure::new(
            "io-error",
            format!(
                "cannot write the grammar cache {}: {error}",
                directory.display()
            ),
        )
    };
    fs::create_dir_all(directory).map_err(failed)?;
    let stage = |contents: &[u8]| {
        let mut file = tempfile::Builder::new()
            .prefix(".mara-tmp-")
            .tempfile_in(directory)?;
        file.write_all(contents)?;
        file.as_file().sync_all()?;
        Ok(file)
    };
    let mut staged = Vec::new();
    for (name, contents) in files {
        staged.push((name, stage(contents).map_err(failed)?));
    }
    for (name, file) in staged {
        file.persist(directory.join(name))
            .map_err(|error| failed(error.error))?;
    }
    Ok(())
}

/// `{"format_version":1,"language","version","checksum","repository","tests","fetched","pinned"}`,
/// and a line of what happened. `tests` is `null` or the `commit`, `checksum` and `fetched` of the
/// test query. `fetched` says of the grammar and of the test query whether each was fetched.
fn respond(
    language: &str,
    pin: &GrammarPin,
    tests: Option<&TestsPin>,
    shown: &str,
    (fetched, fetched_tests): (bool, bool),
    pinned: bool,
) -> Response {
    let checksum = format!("{CHECKSUM_PREFIX}{}", pin.checksum);
    let mut json = String::new();
    let mut object = Object::new(&mut json);
    object.number("format_version", FORMAT_VERSION);
    object.string("language", language);
    object.string("version", &pin.version);
    object.string("checksum", &checksum);
    object.optional_string("repository", pin.repository.as_deref());
    match tests {
        None => object.optional_string("tests", None),
        Some(tests) => {
            let mut inner = Object::new(object.key("tests"));
            inner.string("commit", &tests.commit);
            inner.string("checksum", &format!("{CHECKSUM_PREFIX}{}", tests.checksum));
            inner.bool("fetched", fetched_tests);
            inner.end();
        }
    }
    object.bool("fetched", fetched);
    object.bool("pinned", pinned);
    object.end();
    let got = match fetched {
        true => format!("fetched from {shown}"),
        false => "already in the grammar cache".to_owned(),
    };
    let tests = match tests {
        None => String::new(),
        Some(tests) => format!(
            ", with the test query of commit {} ({CHECKSUM_PREFIX}{}){}",
            tests.commit,
            tests.checksum,
            match fetched_tests {
                true => " fetched",
                false => "",
            }
        ),
    };
    let pinned = match pinned {
        true => format!("pinned in {CONFIG_PATH}"),
        false => format!("already pinned in {CONFIG_PATH}"),
    };
    Response {
        json,
        human: format!(
            "the {language} grammar {} ({checksum}): {got}{tests}, {pinned}\n",
            pin.version
        ),
        status: SUCCESS,
    }
}
