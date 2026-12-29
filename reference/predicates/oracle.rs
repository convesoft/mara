//! What Rust makes of the cases of reference/predicates.mjs, which appends `fn query` of Mara's
//! crates/mara/src/grammar.rs to this file and builds it with the crates of Cargo.lock.
//!
//! oracle queries CHECKOUT INPUTS OUT   writes OUT/queries.in, what tree-sitter's C library says,
//!                                      OUT/queries.want, what the Rust API makes of it, and
//!                                      OUT/found.in, the expressions and texts of those queries
//! oracle suite DIRECTORY OUT           the expressions in the tests of the regex crate
//! oracle edges TEMPLATES OUT           each template with the last count N that the crate accepts,
//!                                      and with one more
//! oracle expressions|scalars|sizes IN OUT
//!
//! A word is `:` and its bytes, with `%xx` for some.
use regex_automata::{MatchKind, meta, util::syntax};
use std::collections::BTreeSet;
use std::ffi::c_char;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use tree_sitter::{
    CaptureQuantifier, Language, Parser, Query, QueryCursor, QueryErrorKind, QueryPredicateArg,
    QueryProperty, StreamingIterator, WasmStore, ffi, wasmtime,
};

fn word(bytes: &[u8]) -> String {
    let mut out = String::from(":");
    for &b in bytes {
        if (33..127).contains(&b) && b != b'%' {
            out.push(b as char);
        } else {
            write!(out, "%{b:02x}").unwrap();
        }
    }
    out
}

fn bytes(word: &str) -> Vec<u8> {
    let (d, mut out, mut i) = (word.as_bytes(), vec![], 1);
    while i < d.len() {
        if d[i] == b'%' {
            out.push(u8::from_str_radix(&word[i + 1..i + 3], 16).unwrap());
            i += 3;
        } else {
            out.push(d[i]);
            i += 1;
        }
    }
    out
}

fn text(word: &str) -> String {
    String::from_utf8(bytes(word)).unwrap()
}

/// `f` of each line, in the order of the lines, eight at a time.
fn each<T: Send>(lines: &[&str], f: impl Fn(&str) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut mine = vec![];
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(line) = lines.get(i) else {
                return mine;
            };
            mine.push((i, f(line)));
        }
    };
    let mut all: Vec<(usize, T)> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..8).map(|_| scope.spawn(work)).collect();
        runs.into_iter()
            .flat_map(|run| run.join().unwrap())
            .collect()
    });
    all.sort_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, found)| found).collect()
}

/// What the cases need of the queries that Mara ships and those of INPUTS.
#[derive(Default)]
struct Cases {
    raw: String,
    want: String,
    expressions: BTreeSet<String>,
    texts: BTreeSet<Vec<u8>>,
}

struct Case {
    name: String,
    tags: String,
    tests: Option<String>,
    files: Vec<Vec<u8>>,
}

/// Writes what the C library says of one query source.
unsafe fn raw(language: &Language, source: &str, cases: &mut Cases) -> Option<*mut ffi::TSQuery> {
    let out = &mut cases.raw;
    writeln!(out, "part {}", word(source.as_bytes())).unwrap();
    let length = source.len() as u32;
    let (mut offset, mut error) = (0, 0);
    unsafe {
        let pointer = language.clone().into_raw();
        let query = ffi::ts_query_new(
            pointer,
            source.as_ptr().cast(),
            length,
            &mut offset,
            &mut error,
        );
        ffi::ts_language_delete(pointer);
        if query.is_null() {
            writeln!(out, "error {offset} {error} {}", language.abi_version()).unwrap();
            return None;
        }
        let text = |at: *const c_char, length: u32| {
            std::slice::from_raw_parts(at.cast::<u8>(), length as usize).to_vec()
        };
        let captures = ffi::ts_query_capture_count(query);
        out.push_str("names");
        for i in 0..captures {
            let mut n = 0;
            let name = ffi::ts_query_capture_name_for_id(query, i, &mut n);
            write!(out, " {}", word(&text(name, n))).unwrap();
        }
        out.push_str("\nstrings");
        let mut strings = vec![];
        for i in 0..ffi::ts_query_string_count(query) {
            let mut n = 0;
            let value = ffi::ts_query_string_value_for_id(query, i, &mut n);
            strings.push(text(value, n));
            write!(out, " {}", word(&strings[i as usize])).unwrap();
        }
        out.push('\n');
        for i in 0..ffi::ts_query_pattern_count(query) {
            let start = ffi::ts_query_start_byte_for_pattern(query, i);
            write!(out, "pattern {start}").unwrap();
            for c in 0..captures {
                let quantifier = ffi::ts_query_capture_quantifier_for_id(query, i, c);
                write!(out, " {quantifier}").unwrap();
            }
            out.push_str("\nsteps");
            let mut n = 0;
            let steps = ffi::ts_query_predicates_for_pattern(query, i, &mut n);
            let steps = if n == 0 {
                &[][..]
            } else {
                std::slice::from_raw_parts(steps, n as usize)
            };
            for step in steps {
                write!(out, " {} {}", step.type_, step.value_id).unwrap();
            }
            out.push('\n');
            for three in steps.windows(3) {
                let kinds = [three[0].type_, three[1].type_, three[2].type_];
                if kinds == [2, 1, 2] && strings[three[0].value_id as usize].ends_with(b"match?") {
                    let written = strings[three[2].value_id as usize].clone();
                    cases
                        .expressions
                        .insert(String::from_utf8(written).unwrap());
                }
            }
        }
        Some(query)
    }
}

fn property(p: &QueryProperty) -> String {
    let value = (p.value.as_ref()).map_or("-".to_owned(), |value| word(value.as_bytes()));
    let capture = p.capture_id.map_or(-1, |id| id as i64);
    format!("{} {value} {capture}", word(p.key.as_bytes()))
}

fn describe(query: &Query, out: &mut String) {
    for i in 0..query.pattern_count() {
        write!(out, "pattern {i}").unwrap();
        for p in query.property_settings(i) {
            write!(out, " set {}", property(p)).unwrap();
        }
        for (p, holds) in query.property_predicates(i) {
            write!(out, " is {holds} {}", property(p)).unwrap();
        }
        for p in query.general_predicates(i) {
            write!(out, " other {}", word(p.operator.as_bytes())).unwrap();
            for arg in &p.args {
                match arg {
                    QueryPredicateArg::Capture(id) => write!(out, " @{id}").unwrap(),
                    QueryPredicateArg::String(text) => {
                        write!(out, " {}", word(text.as_bytes())).unwrap();
                    }
                }
            }
        }
        out.push('\n');
    }
}

/// Writes the matches of a file: all that the C library finds, and those that Rust keeps.
fn matches(
    raw: *const ffi::TSQuery,
    query: &Query,
    parser: &mut Parser,
    case: &Case,
    cases: &mut Cases,
) {
    for file in &case.files {
        let tree = parser.parse(file, None).unwrap();
        writeln!(cases.raw, "file {}", word(file)).unwrap();
        writeln!(cases.want, "file").unwrap();
        unsafe {
            let cursor = ffi::ts_query_cursor_new();
            ffi::ts_query_cursor_exec(cursor, raw, tree.root_node().into_raw());
            let mut found = std::mem::zeroed::<ffi::TSQueryMatch>();
            while ffi::ts_query_cursor_next_match(cursor, &mut found) {
                write!(cases.raw, "match {}", found.pattern_index).unwrap();
                for i in 0..found.capture_count as usize {
                    let capture = &*found.captures.add(i);
                    let from = ffi::ts_node_start_byte(capture.node);
                    let to = ffi::ts_node_end_byte(capture.node);
                    write!(cases.raw, " {} {from} {to}", capture.index).unwrap();
                    let shipped = case.name.starts_with("shipped");
                    if shipped && to - from < 60 && cases.texts.len() < 1500 {
                        cases
                            .texts
                            .insert(file[from as usize..to as usize].to_vec());
                    }
                }
                cases.raw.push('\n');
            }
            ffi::ts_query_cursor_delete(cursor);
        }
        let mut cursor = QueryCursor::new();
        let mut kept = cursor.matches(query, tree.root_node(), &file[..]);
        while let Some(found) = kept.next() {
            write!(cases.want, "match {}", found.pattern_index).unwrap();
            for c in found.captures() {
                let (from, to) = (c.node.start_byte(), c.node.end_byte());
                write!(cases.want, " {} {from} {to}", c.index).unwrap();
            }
            cases.want.push('\n');
        }
    }
}

fn run(case: &Case, language: &Language, parser: &mut Parser, cases: &mut Cases) {
    let name = word(case.name.as_bytes());
    writeln!(cases.raw, "case {name}").unwrap();
    writeln!(cases.want, "case {name}").unwrap();
    let mut sources = vec![case.tags.clone()];
    if let Some(tests) = &case.tests {
        sources.extend([tests.clone(), format!("{}\n{tests}", case.tags)]);
    }
    let made: Vec<_> = (sources.iter())
        .map(|source| unsafe { raw(language, source, cases) })
        .collect();
    match query(language, &case.tags, case.tests.as_deref()) {
        Err(why) => writeln!(cases.want, "refused {}", word(why.as_bytes())).unwrap(),
        Ok(query) => {
            describe(&query, &mut cases.want);
            matches(made.last().unwrap().unwrap(), &query, parser, case, cases);
        }
    }
    for query in made.into_iter().flatten() {
        unsafe { ffi::ts_query_delete(query) }
    }
}

/// The raw string constants of a test file of Mara, as sources of its language.
fn constants(path: &Path) -> Vec<(String, Vec<u8>)> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut found = vec![];
    // A constant can hold a line that starts with `const` itself.
    for (at, _) in text.match_indices("\nconst ") {
        let Some((name, rest)) = text[at + 7..].split_once(": &str = r") else {
            continue;
        };
        if name.contains('\n') {
            continue;
        }
        let hashes = rest.len() - rest.trim_start_matches('#').len();
        let rest = &rest[hashes + 1..];
        let Some(end) = rest.find(&format!("\"{}", "#".repeat(hashes))) else {
            continue;
        };
        found.push((name.to_owned(), rest.as_bytes()[..end].to_vec()));
    }
    found
}

/// The sources below `directory` with one of `extensions` that are not too large.
fn walk(directory: &Path, extensions: &[&str], out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = (fs::read_dir(directory).unwrap())
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().unwrap().to_str().unwrap();
        if path.is_symlink() || ["target", "node_modules", ".git"].contains(&name) {
            continue;
        }
        if path.is_dir() {
            walk(&path, extensions, out);
        } else if (path.extension()).is_some_and(|e| extensions.contains(&e.to_str().unwrap()))
            && path.metadata().unwrap().len() < 40_000
        {
            out.push(path);
        }
    }
}

/// A grammar, its symbol, the extensions of its files and the shared constants in its language.
type Grammar = (
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);
const GRAMMARS: [Grammar; 13] = [
    ("apex", "apex", &["cls"], &[]),
    ("blood", "blood", &["blood"], &[]),
    ("css", "css", &["css"], &[]),
    ("go", "go", &["go"], &["GO"]),
    ("html", "html", &["html"], &[]),
    ("javascript", "javascript", &["js", "mjs"], &["VITEST"]),
    ("lean", "lean_lazy", &["lean"], &["LSPEC"]),
    ("postgres", "postgres", &["sql"], &[]),
    ("python", "python", &["py"], &["PYTEST"]),
    ("rust", "rust", &["rs"], &["RUST", "GENERATED", "MODULES"]),
    ("shell", "bash", &["sh"], &["BATS"]),
    ("typescript", "typescript", &["ts"], &["VITEST"]),
    ("yaml", "yaml", &["yml", "yaml"], &[]),
];

fn wasm(checkout: &Path, name: &str) -> PathBuf {
    let fixture = checkout
        .join("crates/mara/tests/fixtures/grammars")
        .join(name);
    (fs::read_dir(&fixture).unwrap())
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|e| e == "wasm"))
        .unwrap()
}

/// The queries of INPUTS, which are for Python: each line of predicates.txt in the frames, and
/// each query of queries.txt, as `tags.scm` and as a test query.
fn own_cases(inputs: &Path, tags: &str) -> Vec<Case> {
    let read = |name: &str| fs::read_to_string(inputs.join(name)).unwrap();
    let python = fs::read(inputs.join("python.txt")).unwrap();
    let (frame, test_frame) = (read("frame.scm"), read("test-frame.scm"));
    let mut all = vec![];
    let mut add = |name: String, source: String, test: String| {
        let files = vec![python.clone()];
        let as_test = format!("{name}, as a test query");
        all.push(Case {
            name,
            tags: source,
            tests: None,
            files: files.clone(),
        });
        all.push(Case {
            name: as_test,
            tags: tags.to_owned(),
            tests: Some(test),
            files,
        });
    };
    for (i, line) in read("predicates.txt").lines().enumerate() {
        if !line.is_empty() && !line.starts_with(';') {
            let line = line.replace("\\n", "\n");
            let name = format!("line {} {line}", i + 1);
            add(
                name,
                frame.replace("{P}", &line),
                test_frame.replace("{P}", &line),
            );
        }
    }
    for query in read("queries.txt").split("=== ").skip(1) {
        let (title, body) = query.split_once('\n').unwrap();
        let crlf = title.contains("CRLF");
        let body = if crlf {
            body.replace('\n', "\r\n")
        } else {
            body.to_owned()
        };
        add(title.to_owned(), body.clone(), body);
    }
    all
}

fn queries(checkout: &Path, inputs: &Path, out: &Path) {
    let engine = wasmtime::Engine::default();
    let mut cases = Cases::default();
    for (name, symbol, extensions, shared) in GRAMMARS {
        let mut store = WasmStore::new(&engine).unwrap();
        let wasm = fs::read(wasm(checkout, name)).unwrap();
        let language = store.load_language(symbol, &wasm).unwrap();
        let mut parser = Parser::new();
        parser.set_wasm_store(store).unwrap();
        parser.set_language(&language).unwrap();
        let fixture = checkout
            .join("crates/mara/tests/fixtures/grammars")
            .join(name);
        let shipped = checkout.join("queries").join(name);
        let tags = fs::read_to_string(fixture.join("tags.scm"))
            .or_else(|_| fs::read_to_string(shipped.join("tags.scm")))
            .unwrap();
        let tests = fs::read_to_string(shipped.join("tests.scm")).ok();
        let mut paths = vec![];
        walk(checkout, extensions, &mut paths);
        let step = paths.len().div_ceil(16).max(1);
        let mut files: Vec<Vec<u8>> = (paths.iter().step_by(step))
            .map(|path| fs::read(path).unwrap())
            .collect();
        let code = checkout.join("crates/mara/tests/code");
        files.extend(
            constants(&code.join(format!("{name}.rs")))
                .into_iter()
                .map(|c| c.1),
        );
        files.extend(
            (constants(&code.join("declarations.rs")).into_iter())
                .filter(|c| shared.contains(&&*c.0))
                .map(|c| c.1),
        );
        assert!(!files.is_empty(), "no source for {name}");
        let mut all = vec![Case {
            name: format!("shipped {name}"),
            tags: tags.clone(),
            tests,
            files,
        }];
        if name == "python" {
            all.extend(own_cases(inputs, &tags));
        }
        for case in all {
            run(&case, &language, &mut parser, &mut cases);
        }
    }
    let mut found = String::new();
    for text in &cases.texts {
        writeln!(found, "text {}", word(text)).unwrap();
    }
    for expression in &cases.expressions {
        writeln!(found, "regex {}", word(expression.as_bytes())).unwrap();
    }
    fs::write(out.join("queries.in"), cases.raw).unwrap();
    fs::write(out.join("queries.want"), cases.want).unwrap();
    fs::write(out.join("found.in"), found).unwrap();
}

fn suite(directory: &Path) -> String {
    let mut out = String::new();
    let mut paths = vec![];
    walk(directory, &["toml"], &mut paths);
    for path in paths {
        let table: toml::Table = fs::read_to_string(path).unwrap().parse().unwrap();
        for test in table["test"].as_array().unwrap() {
            let regex = &test["regex"];
            let one = std::slice::from_ref(regex);
            for written in regex.as_array().map_or(one, |all| all) {
                writeln!(out, "{}", word(written.as_str().unwrap().as_bytes())).unwrap();
            }
        }
    }
    out
}

/// The answers for the lines `regex`, on each of the lines `text` before them.
fn expressions(input: &str) -> String {
    let of = |prefix| {
        input
            .lines()
            .filter_map(move |line| line.strip_prefix(prefix))
    };
    let texts: Vec<Vec<u8>> = of("text ").map(bytes).collect();
    let lines: Vec<&str> = of("regex ").collect();
    let answer = |line: &str| match regex::bytes::Regex::new(&text(line)) {
        Err(_) => format!("{line} invalid\n"),
        Ok(found) => {
            let bits = texts
                .iter()
                .map(|t| if found.is_match(t) { '1' } else { '0' });
            format!("{line} {}\n", bits.collect::<String>())
        }
    };
    each(&lines, answer).concat()
}

/// The ranges of scalars in which `line` finds each scalar alone.
fn scalars(line: &str) -> String {
    let Ok(regex) = regex::bytes::Regex::new(&text(line)) else {
        return format!("{line} invalid\n");
    };
    let (mut out, mut from) = (line.to_owned(), None);
    for c in 0..=0x110000 {
        let found = char::from_u32(c)
            .is_some_and(|c| regex.is_match(c.encode_utf8(&mut [0; 4]).as_bytes()));
        match (found, from) {
            (true, None) => from = Some(c),
            (false, Some(first)) => {
                write!(out, " {first}-{}", c - 1).unwrap();
                from = None;
            }
            _ => {}
        }
    }
    out.push('\n');
    out
}

/// `Builder::default` and `build_one_bytes` of regex/src/builders.rs. The error says whether the
/// size was why.
fn build(text: &str, limit: usize) -> Result<(), bool> {
    let config = meta::Config::new()
        .match_kind(MatchKind::LeftmostFirst)
        .utf8_empty(false)
        .nfa_size_limit(Some(limit))
        .hybrid_cache_capacity(2 * (1 << 20));
    let syntax = syntax::Config::new().utf8(false);
    let mut builder = meta::Builder::new();
    let built = builder.configure(config).syntax(syntax).build(text);
    built
        .map(|_| ())
        .map_err(|error| error.size_limit().is_some())
}

/// The smallest `nfa_size_limit` that the crate accepts, or `any` where it accepts 0.
fn size(text: &str) -> String {
    match build(text, 0) {
        Ok(()) => return "any".into(),
        Err(false) => return "invalid".into(),
        Err(true) => {}
    }
    let (mut low, mut high) = (0, 1024);
    while build(text, high).is_err() {
        low = high;
        high *= 2;
        if high > 32 << 20 {
            return "over".into();
        }
    }
    while high - low > 1 {
        let middle = (low + high) / 2;
        if build(text, middle).is_err() {
            low = middle;
        } else {
            high = middle;
        }
    }
    high.to_string()
}

fn accepted(text: &str) -> bool {
    match regex::bytes::Regex::new(text) {
        Ok(_) => true,
        Err(regex::Error::CompiledTooBig(limit)) => {
            assert_eq!(limit, 10 << 20);
            false
        }
        Err(_) => false,
    }
}

/// Each size, and whether `Regex::new` accepts the expression. A real query with `#match?` must
/// say the same.
fn sizes(input: &str, language: &Language) -> String {
    let lines: Vec<&str> = input.lines().collect();
    let found = each(&lines, |line| {
        let written = text(line);
        (size(&written), accepted(&written))
    });
    let mut out = String::new();
    for (line, (size, accepted)) in lines.iter().zip(found) {
        let written = text(line);
        // A query cannot hold a NUL.
        if !written.contains('\0') {
            let quoted = (written.replace('\\', "\\\\").replace('"', "\\\""))
                .replace('\n', "\\n")
                .replace('\r', "\\r")
                .replace('\t', "\\t");
            let source = format!("((identifier) @a (#match? @a \"{quoted}\"))");
            let made = Query::new(language, &source);
            if let Err(error) = &made {
                assert!(matches!(error.kind, QueryErrorKind::Predicate), "{error:?}");
                assert!(error.message.starts_with("Invalid regex '"));
            }
            assert_eq!(made.is_ok(), accepted, "{line}");
        }
        let verdict = if accepted { "accepted" } else { "refused" };
        writeln!(out, "{line} {size} {verdict}").unwrap();
    }
    out
}

/// `template` with the last count that is accepted, and with one more. Acceptance only falls as the
/// count grows.
fn edge(template: &str) -> String {
    let with = |count: usize| template.replace('N', &count.to_string());
    let (mut low, mut high) = (3, 400_000);
    assert!(accepted(&with(low)) && !accepted(&with(high)), "{template}");
    while high - low > 1 {
        let middle = (low + high) / 2;
        if accepted(&with(middle)) {
            low = middle;
        } else {
            high = middle;
        }
    }
    let lines = [low, low + 1].map(|count| format!("{}\n", word(with(count).as_bytes())));
    lines.concat()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(|arg| &**arg).collect();
    let read = |path: &str| fs::read_to_string(path).unwrap();
    let (answer, to) = match args[..] {
        ["queries", checkout, inputs, out] => {
            return queries(Path::new(checkout), Path::new(inputs), Path::new(out));
        }
        ["suite", directory, out] => (suite(Path::new(directory)), out),
        ["edges", templates, out] => (
            each(&read(templates).lines().collect::<Vec<_>>(), edge).concat(),
            out,
        ),
        ["expressions", input, out] => (expressions(&read(input)), out),
        ["scalars", input, out] => (
            each(&read(input).lines().collect::<Vec<_>>(), scalars).concat(),
            out,
        ),
        ["sizes", input, out, checkout] => {
            let engine = wasmtime::Engine::default();
            let mut store = WasmStore::new(&engine).unwrap();
            let wasm = fs::read(wasm(Path::new(checkout), "python")).unwrap();
            let language = store.load_language("python", &wasm).unwrap();
            (sizes(&read(input), &language), out)
        }
        _ => panic!("unknown arguments {args:?}"),
    };
    fs::write(to, answer).unwrap();
}
