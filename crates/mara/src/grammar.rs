//! Grammars of the grammar level: a pinned grammar's files in the per-user cache, checked against
//! the pin, loaded into tree-sitter's WebAssembly store and run on a thread of its own, which a
//! request leaves behind when it does not answer in time.
//!
//! A grammar is WebAssembly that Mara did not write. It runs in tree-sitter's store, which gives
//! it no file, network or native code and at most 128 MiB of memory; a trap ends the parse
//! without a tree. Mara bounds its time: a parse and its tags query are cancelled after a budget
//! that grows with the file, and a grammar whose thread does not answer by twice that budget
//! and 1 s more, or that does not load within 10 s, is dropped for the rest of the
//! process, its thread left running. The record of dropped grammars is the process's, so that no
//! later request of any project waits on one again. Each grammar loads under a lock of its own,
//! so that a slow load holds up only the requests that need that grammar.

mod module;

use std::collections::HashMap;
use std::fs;
use std::ops::{ControlFlow, Range};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, TryLockError};
use std::thread;
use std::time::{Duration, Instant};

use mara_engine::code::{Named, NamedModule, NamedTest, Syntax, SyntaxDeclaration};
use mara_engine::config::{CHECKSUM_PREFIX, CONFIG_PATH, GrammarPin, Language, TestsPin};
use mara_engine::diagnostic::Diagnostic;
use mara_engine::hash::Hash;
use tree_sitter::{
    CaptureQuantifier, LANGUAGE_VERSION, MIN_COMPATIBLE_LANGUAGE_VERSION, Node, ParseOptions,
    Parser, Query, QueryCursor, QueryCursorOptions, QueryMatch, StreamingIterator, Tree, WasmStore,
    wasmtime,
};

use crate::hooks::{self, Hook};
use crate::session::lock;

/// A pinned grammar that is not in the cache, does not match its pin or cannot be used.
pub const UNAVAILABLE_GRAMMAR: &str = "unavailable-grammar";
/// The grammar's WebAssembly module in its cache directory.
pub const WASM_FILE: &str = "grammar.wasm";
/// The grammar's upstream `queries/tags.scm`, or Mara's (ADR-OWN-TAGS-QUERIES), in its cache directory.
pub const TAGS_FILE: &str = "tags.scm";
/// Mara's test query (ADR-OWN-TEST-QUERIES) in its cache directory, added to the grammar's `tags.scm`.
pub const TESTS_FILE: &str = "tests.scm";

/// Node kinds that are comments.
const COMMENTS: &[&str] = &["comment", "line_comment", "block_comment"];
/// The node kind of a documentation comment that is no part of a node in [`COMMENTS`]. It counts as a
/// comment only where it is a line comment, as `/// …` in Blood. The documentation blocks of Lean 4
/// have the same kind and hold no markers.
const DOC_COMMENT: &str = "doc_comment";
/// Node kinds that are attributes, decorators or annotations, which may stand between a marker's
/// comment and its declaration.
const ATTRIBUTES: &[&str] = &[
    "attribute_item",
    "inner_attribute_item",
    "decorator",
    "annotation",
    "marker_annotation",
    "attribute_list",
];

/// Node kinds of HTML tags. A tag holds no comment, but tree-sitter-html finds one where an attribute
/// value starts with `<!--`.
const TAGS: &[&str] = &["start_tag", "self_closing_tag", "end_tag"];

/// The time a grammar may take to load: to compile, instantiate and initialize.
const LOAD_LIMIT: Duration = Duration::from_secs(10);
/// The time a parse may take, besides [`BYTES_PER_SECOND`].
const BASE_BUDGET: Duration = Duration::from_secs(1);
/// How many bytes of a file add one second to its budget.
const BYTES_PER_SECOND: usize = 256 * 1024;

/// The per-user directory of cached grammars: `$XDG_CACHE_HOME/mara/grammars` when that variable
/// is an absolute path, else `~/.cache/mara/grammars`. On macOS it is
/// `~/Library/Caches/mara/grammars`, and on Windows `%LOCALAPPDATA%\mara\grammars`. `None` when
/// the environment lacks the variable that the path needs.
pub fn cache_root() -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").filter(|home| !home.is_empty());
    let cache = if cfg!(target_os = "macos") {
        PathBuf::from(home()?).join("Library/Caches")
    } else if cfg!(windows) {
        PathBuf::from(std::env::var_os("LOCALAPPDATA").filter(|dir| !dir.is_empty())?)
    } else {
        match std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from) {
            Some(cache) if cache.is_absolute() => cache,
            _ => PathBuf::from(home()?).join(".cache"),
        }
    };
    Some(cache.join("mara").join("grammars"))
}

/// The directory of the grammar that `pin` pins for `language` below `root`:
/// `<language>/<version>/<checksum>`, the checksum in hexadecimal.
pub fn grammar_dir(root: &Path, language: &str, pin: &GrammarPin) -> PathBuf {
    root.join(language)
        .join(&pin.version)
        .join(pin.checksum.to_string())
}

/// The directory of the test query that `pin` pins for `language`, beside the grammars at `root`:
/// `tests/<language>/<commit>/<checksum>`.
pub fn tests_dir(root: &Path, language: &str, pin: &TestsPin) -> PathBuf {
    root.with_file_name("tests")
        .join(language)
        .join(&pin.commit)
        .join(pin.checksum.to_string())
}

/// The checksum of a grammar's files: the BLAKE3 hash of the BLAKE3 hashes of its `.wasm` and
/// its `tags.scm`, in that order.
pub fn checksum(wasm: &[u8], tags: &[u8]) -> Hash {
    let mut hashes = Vec::with_capacity(64);
    hashes.extend_from_slice(Hash::of_bytes(wasm).as_bytes());
    hashes.extend_from_slice(Hash::of_bytes(tags).as_bytes());
    Hash::of_bytes(&hashes)
}

/// The grammars of this process: those loaded, each kept until its files' stats change, and
/// those dropped, each kept until the process ends. Every request and project the process serves
/// shares them. The registry is locked only to look a grammar up, never across a load.
#[derive(Debug, Default)]
struct Registry {
    /// By language name and [`Language::grammar_key`].
    slots: HashMap<(String, Hash), Arc<Slot>>,
    /// As `slots`, with the reason.
    dropped: HashMap<(String, Hash), String>,
}

/// The place of one grammar, which a load holds locked: requests for that grammar wait for the
/// load and share what it gives, and those for other grammars do not wait.
#[derive(Debug, Default)]
struct Slot {
    loaded: Mutex<Option<Loaded>>,
    /// How many loads have ended, so that a request tells whether one ended while it waited.
    attempts: AtomicU64,
}

#[derive(Debug)]
struct Loaded {
    /// The directory of the files it was loaded from.
    directory: PathBuf,
    /// Those of its `.wasm`, its `tags.scm` and the test query it pins.
    stats: Option<Vec<Stat>>,
    grammar: Result<Arc<Grammar>, String>,
}

/// What tells that a cached file changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stat {
    length: u64,
    modified: Option<std::time::SystemTime>,
    #[cfg(unix)]
    inode: u64,
}

impl Stat {
    fn of(path: &Path) -> Option<Stat> {
        let metadata = fs::metadata(path).ok()?;
        Some(Stat {
            length: metadata.len(),
            modified: metadata.modified().ok(),
            #[cfg(unix)]
            inode: std::os::unix::fs::MetadataExt::ino(&metadata),
        })
    }
}

/// The registry of this process, locked.
fn registry() -> MutexGuard<'static, Registry> {
    static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
    lock(REGISTRY.get_or_init(Mutex::default))
}

/// Why the grammar of `key` is dropped for the process, if it is.
fn dropped(key: &(String, Hash)) -> Option<String> {
    registry().dropped.get(key).cloned()
}

/// Drops the grammar of `key` for the rest of the process, for `reason` unless it was dropped
/// before. Its slot leaves the registry, so that a grammar it holds is released once no request
/// holds the slot.
fn drop_for_process(key: &(String, Hash), reason: String) {
    let mut registry = registry();
    registry.dropped.entry(key.clone()).or_insert(reason);
    let slot = registry.slots.remove(key);
    drop(registry);
    drop(slot);
}

/// The grammar that `language` pins, loaded unless this process loaded it from files whose
/// stats are unchanged: `None` without a pin, else the grammar or its `unavailable-grammar`
/// diagnostic at the configuration line of the pin. A grammar dropped in this process is
/// neither loaded nor waited on. A request waits only for a load of the same grammar.
pub fn get(language: &Language) -> Option<Result<Arc<Grammar>, Diagnostic>> {
    let pin = language.grammar.as_ref()?;
    let key = (language.name.clone(), language.grammar_key()?);
    let slot = {
        let mut registry = registry();
        if let Some(reason) = registry.dropped.get(&key) {
            return Some(Err(unavailable(language, reason)));
        }
        Arc::clone(registry.slots.entry(key.clone()).or_default())
    };
    let Some(root) = cache_root() else {
        let reason = "is not cached: the environment names no home directory for the cache";
        return Some(Err(unavailable(language, reason)));
    };
    let directory = grammar_dir(&root, &language.name, pin);
    let mut files = vec![directory.join(WASM_FILE), directory.join(TAGS_FILE)];
    if let Some(tests) = &language.tests {
        files.push(tests_dir(&root, &language.name, tests).join(TESTS_FILE));
    }
    let seen = slot.attempts.load(Ordering::Acquire);
    let mut held = match slot.loaded.try_lock() {
        Ok(loaded) => loaded,
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
        Err(TryLockError::WouldBlock) => {
            event("wait", &key.0);
            lock(&slot.loaded)
        }
    };
    // Dropped while this request waited for another's load of it, as when that load timed out.
    if let Some(reason) = dropped(&key) {
        return Some(Err(unavailable(language, &reason)));
    }
    // A load of the same files that ended while this request waited gives its grammar or its
    // failure to this request too; a later request checks the files again and loads again after
    // a failure.
    let shared = slot.attempts.load(Ordering::Acquire) != seen;
    let stats: Option<Vec<Stat>> = files.iter().map(|file| Stat::of(file)).collect();
    let reusable = held.as_ref().is_some_and(|loaded| {
        (shared && loaded.directory == directory)
            || (loaded.stats.is_some() && loaded.stats == stats && loaded.grammar.is_ok())
    });
    let loaded = match &mut *held {
        Some(loaded) if reusable => loaded,
        empty_or_stale => {
            let grammar = load(&key, language, pin, &files).map(Arc::new);
            let fresh = empty_or_stale.insert(Loaded {
                directory,
                stats,
                grammar,
            });
            slot.attempts.fetch_add(1, Ordering::Release);
            fresh
        }
    };
    let grammar = loaded.grammar.clone();
    drop(held);
    // Dropped during this request's load: by its timeout, or by a stalled parse of the grammar
    // that the load replaced.
    if !reusable && let Some(reason) = dropped(&key) {
        return Some(Err(unavailable(language, &reason)));
    }
    Some(grammar.map_err(|reason| unavailable(language, &reason)))
}

/// The `unavailable-grammar` diagnostic of the grammar that `language` pins, which `reason`
/// says is not used: at the pin's configuration line, naming `mara code add`.
pub fn unavailable(language: &Language, reason: &str) -> Diagnostic {
    let (line, version) = match &language.grammar {
        Some(pin) => (pin.line, pin.version.as_str()),
        None => (1, ""),
    };
    let message = format!(
        "the {} grammar {version} {reason}, so Mara scans its files at the basic level: run \
         `mara code add {}`",
        language.name, language.name
    );
    Diagnostic::error(UNAVAILABLE_GRAMMAR, CONFIG_PATH, line, message)
}

/// The `unavailable-grammar` diagnostic of the file at `path` that the grammar of `language`
/// could not parse, for `reason`: at the pin's configuration line.
pub fn fallback(language: &Language, path: &str, reason: &str) -> Diagnostic {
    let (line, version) = match &language.grammar {
        Some(pin) => (pin.line, pin.version.as_str()),
        None => (1, ""),
    };
    let message = format!(
        "the {} grammar {version} could not parse {path}: {reason}, so Mara scans that file at \
         the basic level",
        language.name
    );
    Diagnostic::error(UNAVAILABLE_GRAMMAR, CONFIG_PATH, line, message)
}

/// Reads `files`, the grammar's and then its test query, checks them against the pins of
/// `language` and loads them on a new thread.
fn load(
    key: &(String, Hash),
    language: &Language,
    pin: &GrammarPin,
    files: &[PathBuf],
) -> Result<Grammar, String> {
    let read = |path: &Path| {
        fs::read(path).map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => {
                format!(
                    "is not in the grammar cache ({} is missing)",
                    path.display()
                )
            }
            _ => format!(
                "cannot be read from the cache ({}: {error})",
                path.display()
            ),
        })
    };
    let (wasm, tags) = (read(&files[0])?, read(&files[1])?);
    let found = checksum(&wasm, &tags);
    if found != pin.checksum {
        return Err(format!(
            "in the cache does not match its pin: its checksum is {CHECKSUM_PREFIX}{found}"
        ));
    }
    let Ok(tags) = String::from_utf8(tags) else {
        return Err("cannot be loaded: its tags.scm is not UTF-8".to_owned());
    };
    let tests = match (&language.tests, files.get(2)) {
        (Some(pin), Some(file)) => {
            let tests = read(file).map_err(|reason| format!("has a test query that {reason}"))?;
            let found = Hash::of_bytes(&tests);
            if found != pin.checksum {
                return Err(format!(
                    "has a test query that in the cache does not match its pin: its checksum is \
                     {CHECKSUM_PREFIX}{found}"
                ));
            }
            Some(
                String::from_utf8(tests)
                    .map_err(|_| "cannot be loaded: its test query is not UTF-8".to_owned())?,
            )
        }
        _ => None,
    };
    let symbol = module::language(&wasm, &key.0.replace('-', "_"))
        .map_err(|reason| format!("cannot be loaded: it is no tree-sitter grammar ({reason})"))?;
    Grammar::start(key, symbol, wasm, tags, tests)
}

/// A loaded grammar and the thread that runs it.
#[derive(Debug)]
pub struct Grammar {
    /// `None` only while the grammar is dropped.
    jobs: Option<Sender<Job>>,
    /// The thread, which a dropped grammar waits for unless it was abandoned: it must not tear
    /// its WebAssembly code down while the process exits.
    worker: Option<thread::JoinHandle<()>>,
    /// Its language's name and the hash of its pins ([`Language::grammar_key`]), under which it is
    /// recorded when abandoned.
    key: (String, Hash),
    /// Where the thread stands with its requests, shared with it: [`GAVE_UP`] once a parse did
    /// not answer in time; the registry keeps the reason.
    state: Arc<AtomicU8>,
    /// Held during a parse, so that one request's wait never includes another's job.
    busy: Mutex<()>,
}

/// A grammar's thread is loading it, and its request waits.
const LOADING: u8 = 0;
/// A grammar's thread answers its request: the request waits for it, and joins it when it
/// releases the grammar.
const ANSWERED: u8 = 1;
/// A grammar's request gave up on its thread, which then never drops what it loaded: it must not
/// tear its WebAssembly code down while the process exits.
const GAVE_UP: u8 = 2;

impl Drop for Grammar {
    fn drop(&mut self) {
        drop(self.jobs.take());
        if let Some(worker) = self.worker.take()
            && self.state.load(Ordering::Acquire) != GAVE_UP
        {
            let _ = worker.join();
        }
    }
}

struct Job {
    contents: Arc<[u8]>,
    budget: Duration,
    reply: Sender<Result<Syntax, String>>,
}

/// Why a file was not scanned at the grammar level.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseFailure {
    /// The grammar could not parse this file, which falls back to the basic level.
    File(String),
    /// The grammar did not answer, and is dropped for the process ([`Grammar::abandoned`] gives
    /// the reason).
    Abandoned,
}

impl Grammar {
    /// Loads the language `symbol` of the module `wasm` with its tags query `tags` and test query
    /// `tests` on a new thread, which keeps them.
    fn start(
        key: &(String, Hash),
        symbol: String,
        wasm: Vec<u8>,
        tags: String,
        tests: Option<String>,
    ) -> Result<Grammar, String> {
        let (jobs, received) = mpsc::channel::<Job>();
        let (ready, loaded) = mpsc::channel::<Result<(), String>>();
        let name = &key.0;
        let state = Arc::new(AtomicU8::new(LOADING));
        let shared = Arc::clone(&state);
        let spawned = thread::Builder::new()
            .name(format!("mara-grammar-{name}"))
            .spawn(move || {
                // Called before the thread drops anything it loaded: parks, keeping it, once the
                // request gave up.
                let answer = || {
                    let answered = shared.compare_exchange(
                        LOADING,
                        ANSWERED,
                        Ordering::AcqRel,
                        Ordering::Acquire,
                    );
                    if answered.is_err() {
                        park_forever();
                    }
                };
                match Worker::load(&symbol, &wasm, &tags, tests.as_deref(), &answer) {
                    Ok(mut worker) => {
                        answer();
                        if ready.send(Ok(())).is_ok() {
                            worker.run(received);
                        }
                        if shared.load(Ordering::Acquire) == GAVE_UP {
                            park_forever();
                        }
                    }
                    Err(reason) => {
                        let _ = ready.send(Err(reason));
                    }
                }
            });
        let worker = match spawned {
            Ok(worker) => worker,
            Err(error) => {
                return Err(format!("cannot be loaded: no thread could start ({error})"));
            }
        };
        let limit = load_limit();
        let mut reply = loaded.recv_timeout(limit);
        if matches!(reply, Err(RecvTimeoutError::Timeout)) {
            let gave_up =
                state.compare_exchange(LOADING, GAVE_UP, Ordering::AcqRel, Ordering::Acquire);
            if gave_up.is_ok() {
                // Its thread is left running, like that of a parse that does not answer.
                let reason = format!(
                    "did not load within {:.1} s and is no longer used in this process",
                    limit.as_secs_f64()
                );
                drop_for_process(key, reason.clone());
                return Err(reason);
            }
            // The thread answered as the time ran out: its answer follows.
            reply = loaded.recv().map_err(|_| RecvTimeoutError::Disconnected);
        }
        match reply {
            Ok(Ok(())) => Ok(Grammar {
                jobs: Some(jobs),
                worker: Some(worker),
                key: key.clone(),
                state,
                busy: Mutex::new(()),
            }),
            Ok(Err(reason)) => {
                // The thread ends once it has dropped what it loaded.
                let _ = worker.join();
                Err(format!("cannot be loaded: {reason}"))
            }
            Err(_) => {
                let _ = worker.join();
                Err("cannot be loaded: its thread stopped while it loaded".to_owned())
            }
        }
    }

    /// Why the grammar is dropped for the process, once a parse did not answer in time.
    pub fn abandoned(&self) -> Option<String> {
        dropped(&self.key)
    }

    /// What the grammar finds in `contents`, the file at `path`, within its budget.
    pub fn parse(&self, contents: &[u8], path: &str) -> Result<Syntax, ParseFailure> {
        let _busy = lock(&self.busy);
        if self.state.load(Ordering::Acquire) == GAVE_UP {
            return Err(ParseFailure::Abandoned);
        }
        let budget = budget(contents.len(), path);
        let (reply, answer) = mpsc::channel();
        let job = Job {
            contents: Arc::from(contents),
            budget,
            reply,
        };
        if self
            .jobs
            .as_ref()
            .is_none_or(|jobs| jobs.send(job).is_err())
        {
            let reason = format!("stopped while it parsed {path} and is no longer used");
            return Err(self.abandon(reason));
        }
        let limit = budget * 2 + Duration::from_secs(1);
        match answer.recv_timeout(limit) {
            Ok(Ok(syntax)) => Ok(syntax),
            Ok(Err(reason)) => Err(ParseFailure::File(reason)),
            Err(RecvTimeoutError::Timeout) => Err(self.abandon(format!(
                "did not return from parsing {path} within {:.1} s and is no longer used in this \
                 process",
                limit.as_secs_f64()
            ))),
            Err(RecvTimeoutError::Disconnected) => Err(self.abandon(format!(
                "stopped while it parsed {path} and is no longer used"
            ))),
        }
    }

    /// Drops the grammar for the rest of the process, for `reason`.
    fn abandon(&self, reason: String) -> ParseFailure {
        // Set first, so that its thread is never waited for once the slot releases it.
        self.state.store(GAVE_UP, Ordering::Release);
        drop_for_process(&self.key, reason);
        ParseFailure::Abandoned
    }
}

/// The time a grammar may take to load.
fn load_limit() -> Duration {
    hooks::number(Hook::GrammarLoadMs).map_or(LOAD_LIMIT, Duration::from_millis)
}

/// The time a grammar may take on a file of `length` bytes.
fn budget(length: usize, path: &str) -> Duration {
    // A test can release one file's timeout between requests in the same process.
    if let Some(events) = hooks::path(Hook::GrammarEvents)
        && fs::read_to_string(events.join("timeout")).is_ok_and(|file| file == path)
    {
        return Duration::ZERO;
    }
    hooks::number(Hook::GrammarBudgetMs).map_or_else(
        || BASE_BUDGET + Duration::from_secs((length / BYTES_PER_SECOND) as u64),
        Duration::from_millis,
    )
}

/// What a pattern of the query finds, by the captures it has: the node and its name.
struct Capture {
    node: Option<u32>,
    name: Option<u32>,
}

impl Capture {
    fn new(query: &Query, kind: &str) -> Capture {
        Capture {
            node: query.capture_index_for_name(&format!("{kind}.definition")),
            name: query.capture_index_for_name(&format!("{kind}.name")),
        }
    }

    /// The node and name of `found`, when its pattern captures both. A pattern that captures the name
    /// in several nodes names it by the text from the first to the last of them.
    fn find<'t>(&self, found: &QueryMatch<'_, 't>, contents: &[u8]) -> Option<(Node<'t>, Named)> {
        let mut captures = found.captures().iter();
        let node = captures.find(|capture| Some(capture.index) == self.node)?;
        let named = Named {
            name: name(found, self.name, contents)?,
            range: node.node.byte_range(),
        };
        Some((node.node, named))
    }
}

/// The text from the first to the last node that `found` captures as `index`, when it captures one.
fn name(found: &QueryMatch, index: Option<u32>, contents: &[u8]) -> Option<String> {
    let mut names = (found.captures().iter()).filter(|capture| Some(capture.index) == index);
    let first = names.next()?.node;
    let last = names.next_back().map_or(first, |capture| capture.node);
    let name = contents.get(first.start_byte()..last.end_byte());
    Some(String::from_utf8_lossy(name.unwrap_or_default()).into_owned())
}

/// The settings of a pattern, as `(#set! test.name.quoted)`, whose `@test.name` or
/// `@namespace.name` captures the quotes around the name too, where the grammar has no node for the
/// text between them.
const QUOTED: [&str; 2] = ["test.name.quoted", "namespace.name.quoted"];

/// The setting of a pattern, `(#set! line.start)`, whose matches count only when their first capture
/// is the first text of its line, where the runner reads lines and not the language's syntax.
const LINE_START: &str = "line.start";

/// By pattern of `query`, whether it has the setting `key`.
fn has_setting(query: &Query, key: &str) -> Vec<bool> {
    let has = |pattern| {
        let settings = query.property_settings(pattern);
        settings.iter().any(|setting| &*setting.key == key)
    };
    (0..query.pattern_count()).map(has).collect()
}

/// Whether only blanks are between the start of the line and `at`.
fn starts_line(contents: &[u8], at: usize) -> bool {
    let before = contents[..at].iter().rev();
    let mut text = before.skip_while(|byte| matches!(byte, b' ' | b'\t'));
    text.next().is_none_or(|byte| *byte == b'\n')
}

/// Extends each test at `opened`, indices of `syntax.tests` and `syntax.declarations`, over its body
/// to one of `closes`: a grammar that does not know the runner's syntax can read the first line of a
/// test, the lines of its body and its end as nodes side by side. Such a grammar can also hide the
/// end, or the start of the next test, so the lines decide what the body is ([`body_end`]). A test
/// without a body keeps the lines of its own node.
fn extend(
    syntax: &mut Syntax,
    contents: &[u8],
    mut opened: Vec<(usize, usize)>,
    mut closes: Vec<Range<usize>>,
) {
    let start = |syntax: &Syntax, test: usize| syntax.tests[test].test.range.start;
    opened.sort_by_key(|&(test, _)| start(syntax, test));
    closes.sort_by_key(|close| close.end);
    for at in 0..opened.len() {
        let (test, declaration) = opened[at];
        let own = syntax.tests[test].test.range.clone();
        let next = opened.get(at + 1).map(|&(next, _)| start(syntax, next));
        let until = next.unwrap_or(contents.len());
        if let Some(end) = body_end(contents, &own, until, &closes) {
            syntax.tests[test].test.range.end = end;
            syntax.declarations[declaration].range.end = end;
        }
    }
}

/// The end of the body of the test that starts at `own`, before `until`: the first of `closes` on
/// the same line, else the one that ends with the first text of the first line that is not indented
/// deeper than the test. The body holds no other text of `own`, as `@test`.
fn body_end(
    contents: &[u8],
    own: &Range<usize>,
    until: usize,
    closes: &[Range<usize>],
) -> Option<usize> {
    let indent = |line: &[u8]| {
        let text = |byte: &u8| !matches!(byte, b' ' | b'\t');
        line.iter().position(text).unwrap_or(line.len())
    };
    let line = contents[..own.start].iter().rposition(|&b| b == b'\n');
    let test_indent = indent(&contents[line.map_or(0, |at| at + 1)..]);
    let word = &contents[own.clone()];
    let mut start = own.end;
    let lines = contents.get(own.end..until)?;
    for (index, line) in lines.split_inclusive(|byte| *byte == b'\n').enumerate() {
        let (depth, end) = (indent(line), start + line.len());
        let close = closes.get(closes.partition_point(|close| close.end <= start));
        let close = close.map(|close| close.end);
        if index == 0 {
            if close.is_some_and(|close| close <= end) {
                return close;
            }
        } else if !line.trim_ascii().is_empty() {
            if line.windows(word.len().max(1)).any(|part| part == word) {
                return None;
            }
            if depth <= test_indent {
                return close.filter(|close| *close == start + depth + 1);
            }
        }
        start = end;
    }
    None
}

/// The source of `node`.
fn text(node: Node, contents: &[u8]) -> String {
    String::from_utf8_lossy(&contents[node.byte_range()]).into_owned()
}

fn declaration(node: Node, name: String) -> SyntaxDeclaration {
    SyntaxDeclaration {
        name,
        range: node.byte_range(),
        parent_start: node.parent().map(|parent| parent.start_byte()),
    }
}

/// The query of `tags` and of `tests`, Mara's test query.
fn query(
    language: &tree_sitter::Language,
    tags: &str,
    tests: Option<&str>,
) -> Result<Query, String> {
    let mut query = Query::new(language, tags)
        .map_err(|error| format!("its tags.scm is no query of the grammar: {error}"))?;
    if let Some(tests) = tests {
        Query::new(language, tests)
            .map_err(|error| format!("its test query is no query of the grammar: {error}"))?;
        query = Query::new(language, &format!("{tags}\n{tests}"))
            .map_err(|error| format!("its queries do not fit together: {error}"))?;
    }
    // tree-sitter hands back a predicate it does not know and matches as if it held.
    let tests: Vec<bool> = (query.capture_names().iter())
        .map(|name| name.starts_with("test.") || name.starts_with("namespace."))
        .collect();
    for pattern in 0..query.pattern_count() {
        let general = (query.general_predicates(pattern).iter())
            .map(|predicate| &*predicate.operator)
            .find(|operator| operator.ends_with('?'));
        let property = (query.property_predicates(pattern).iter())
            .map(|(_, holds)| if *holds { "is?" } else { "is-not?" });
        let unknown = general.or(property.into_iter().next());
        let finds_tests = (query.capture_quantifiers(pattern).iter().zip(&tests))
            .any(|(quantifier, &test)| test && *quantifier != CaptureQuantifier::Zero);
        if let (Some(predicate), true) = (unknown, finds_tests) {
            return Err(format!(
                "its queries find tests with the predicate `#{}`, which Mara does not evaluate",
                predicate
            ));
        }
    }
    Ok(query)
}

/// The parser, its WebAssembly store and the tags query of one grammar, on its own thread.
struct Worker {
    parser: Parser,
    query: Query,
    /// Whether each capture of the query is a definition (`@definition.*`).
    definitions: Vec<bool>,
    name: Option<u32>,
    test: Capture,
    /// Marks a test whose cases can have other names than the test.
    derived: Option<u32>,
    /// Marks a test whose node ends before its body, and the end of such a body.
    open: Option<u32>,
    close: Option<u32>,
    /// For tests and for namespaces, whether each pattern has the setting in [`QUOTED`].
    quoted: [Vec<bool>; 2],
    /// By pattern, whether it has the setting [`LINE_START`].
    line_start: Vec<bool>,
    /// Marks a node whose tests the runner does not run.
    excluded: Option<u32>,
    namespace: Capture,
    module: Capture,
    module_path: Option<u32>,
}

impl Worker {
    /// Loads the grammar, calling `answer` before a failure drops anything it loaded.
    fn load(
        symbol: &str,
        wasm: &[u8],
        tags: &str,
        tests: Option<&str>,
        answer: &dyn Fn(),
    ) -> Result<Worker, String> {
        stall_load(symbol);
        let failed = |reason: String| {
            answer();
            reason
        };
        let engine = wasmtime::Engine::default();
        let mut store = WasmStore::new(&engine).map_err(|error| failed(error.message))?;
        let language = store
            .load_language(symbol, wasm)
            .map_err(|error| failed(error.message))?;
        // Tree-sitter's store refuses another ABI too; the grammar is never used with one.
        let abi = language.abi_version();
        if !(MIN_COMPATIBLE_LANGUAGE_VERSION..=LANGUAGE_VERSION).contains(&abi) {
            return Err(failed(format!(
                "its ABI version is {abi}, and Mara's tree-sitter runtime takes \
                 {MIN_COMPATIBLE_LANGUAGE_VERSION} to {LANGUAGE_VERSION}"
            )));
        }
        let query = query(&language, tags, tests).map_err(failed)?;
        let mut parser = Parser::new();
        parser
            .set_wasm_store(store)
            .and_then(|()| parser.set_language(&language))
            .map_err(|error| failed(error.to_string()))?;
        let definitions = (query.capture_names().iter())
            .map(|name| name.starts_with("definition."))
            .collect();
        let name = query.capture_index_for_name("name");
        Ok(Worker {
            parser,
            test: Capture::new(&query, "test"),
            derived: query.capture_index_for_name("test.derived"),
            open: query.capture_index_for_name("test.open"),
            close: query.capture_index_for_name("test.close"),
            quoted: QUOTED.map(|key| has_setting(&query, key)),
            line_start: has_setting(&query, LINE_START),
            excluded: query.capture_index_for_name("test.excluded"),
            namespace: Capture::new(&query, "namespace"),
            module: Capture::new(&query, "test.module"),
            module_path: query.capture_index_for_name("test.module.path"),
            query,
            definitions,
            name,
        })
    }

    fn run(&mut self, jobs: Receiver<Job>) {
        while let Ok(job) = jobs.recv() {
            stall(&job.contents);
            let deadline = Instant::now() + job.budget;
            let outline = self.outline(&job.contents, deadline);
            if job.reply.send(outline).is_err() {
                return;
            }
        }
    }

    /// The comments, attributes and declarations of `contents`, by `deadline`.
    fn outline(&mut self, contents: &[u8], deadline: Instant) -> Result<Syntax, String> {
        let late = || "it did not finish within its time".to_owned();
        let mut progress = |_: &tree_sitter::ParseState| match Instant::now() < deadline {
            true => ControlFlow::Continue(()),
            false => ControlFlow::Break(()),
        };
        let options = ParseOptions::new().progress_callback(&mut progress);
        let mut read = |at: usize, _| contents.get(at..).unwrap_or_default();
        let tree = self
            .parser
            .parse_with_options(&mut read, None, Some(options));
        self.parser.reset();
        let Some(tree) = tree else {
            return Err(match Instant::now() < deadline {
                true => "it stopped without a tree (a trap, or memory beyond its limit)".to_owned(),
                false => late(),
            });
        };
        let mut syntax = Syntax::default();
        nodes(&tree, contents, &mut syntax);
        let (mut opened, mut closes) = (Vec::new(), Vec::new());
        let mut progress = |_: &tree_sitter::QueryCursorState| match Instant::now() < deadline {
            true => ControlFlow::Continue(()),
            false => ControlFlow::Break(()),
        };
        let options = QueryCursorOptions::new().progress_callback(&mut progress);
        let mut cursor = QueryCursor::new();
        let mut matches =
            cursor.matches_with_options(&self.query, tree.root_node(), contents, options);
        while let Some(found) = matches.next() {
            if self.line_start[found.pattern_index]
                && let Some(first) = found.captures().first()
                && !starts_line(contents, first.node.start_byte())
            {
                continue;
            }
            let captured = |index: Option<u32>| {
                (found.captures().iter()).find(|capture| Some(capture.index) == index)
            };
            // A test or suite that `tags.scm` does not define, as a call in JavaScript, still owns
            // the markers on it.
            let [quoted_tests, quoted_namespaces] = &self.quoted;
            let kinds = [
                (&self.test, true, quoted_tests),
                (&self.namespace, false, quoted_namespaces),
            ];
            for (capture, is_test, quoted) in kinds {
                let Some((node, mut named)) = capture.find(found, contents) else {
                    continue;
                };
                if quoted[found.pattern_index] {
                    let mut name = named.name.chars();
                    name.next();
                    name.next_back();
                    named.name = name.as_str().to_owned();
                }
                syntax
                    .declarations
                    .push(declaration(node, named.name.clone()));
                if is_test {
                    if captured(self.open).is_some() {
                        opened.push((syntax.tests.len(), syntax.declarations.len() - 1));
                    }
                    let derived = captured(self.derived).is_some();
                    syntax.tests.push(NamedTest {
                        test: named,
                        derived,
                    });
                } else {
                    syntax.namespaces.push(named);
                }
            }
            closes.extend(captured(self.close).map(|close| close.node.byte_range()));
            if let Some(node) = captured(self.excluded) {
                syntax.excluded.push(node.node.byte_range());
            }
            let path = captured(self.module_path);
            if let (Some((_, module)), Some(path)) = (self.module.find(found, contents), path) {
                let file = text(path.node, contents);
                syntax.modules.push(NamedModule { module, file });
            }
            let definition = found
                .captures()
                .iter()
                .find(|capture| self.definitions[capture.index as usize]);
            if let (Some(definition), Some(name)) = (definition, name(found, self.name, contents)) {
                // A selector list in CSS can take several lines.
                let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                syntax.declarations.push(declaration(definition.node, name));
            }
        }
        if Instant::now() >= deadline {
            return Err(late());
        }
        extend(&mut syntax, contents, opened, closes);
        Ok(syntax)
    }
}

/// The comment and attribute nodes of `tree`, into `syntax`; none inside another.
fn nodes(tree: &Tree, contents: &[u8], syntax: &mut Syntax) {
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let kind = node.kind();
        let line_doc = || kind == DOC_COMMENT && contents[node.byte_range()].starts_with(b"//");
        let leaf = if COMMENTS.contains(&kind) || line_doc() {
            syntax.comments.push(node.byte_range());
            true
        } else if ATTRIBUTES.contains(&kind) {
            syntax.attributes.push(node.byte_range());
            true
        } else {
            TAGS.contains(&kind)
        };
        if !leaf && cursor.goto_first_child() {
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}

/// A grammar that never returns, for tests in debug builds (ADR-DEBUG-PAUSE-POINT): with
/// `MARA_TEST_GRAMMAR_STALL` set, a file whose contents hold its value is never parsed.
fn stall(contents: &[u8]) {
    let Some(text) = hooks::value(Hook::GrammarStall) else {
        return;
    };
    let text = text.into_encoded_bytes();
    if contents.windows(text.len()).any(|window| window == text) {
        park_forever();
    }
}

/// Parks the calling thread for the rest of the process.
fn park_forever() -> ! {
    loop {
        thread::park();
    }
}

/// A load to hold, for tests in debug builds (ADR-DEBUG-PAUSE-POINT): records the event `load`,
/// and with `MARA_TEST_GRAMMAR_LOAD_STALL` set to the grammar's tree-sitter name, its thread
/// stops before it loads anything: until `hold` is gone from the directory that
/// `MARA_TEST_GRAMMAR_EVENTS` names, or for the rest of the process without that directory.
fn stall_load(symbol: &str) {
    event("load", symbol);
    if hooks::value(Hook::GrammarLoadStall).is_none_or(|name| name != symbol) {
        return;
    }
    let Some(events) = hooks::path(Hook::GrammarEvents) else {
        park_forever();
    };
    let hold = events.join("hold");
    while hold.exists() {
        thread::sleep(Duration::from_millis(10));
    }
}

/// Records `what` for the grammar `name`, for tests in debug builds (ADR-DEBUG-PAUSE-POINT):
/// with `MARA_TEST_GRAMMAR_EVENTS` naming a directory, appends the line `<what> <name>` to its
/// file `events`. The events are `load`, when a grammar's thread starts to load it, and `wait`,
/// when a request finds a load of the grammar it needs in progress and waits for it.
fn event(what: &str, name: &str) {
    hooks::append(Hook::GrammarEvents, format_args!("{what} {name}"));
}
