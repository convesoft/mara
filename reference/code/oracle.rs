//! The answers of Mara's Rust code to the records of codeprobe.blood, byte for byte. reference/code.mjs
//! builds it in target/verify/ with the crates of this checkout and those of Cargo.lock.
//!
//! `events` instead reads source files and gives, for each, what its grammar finds in it as a record, and
//! Mara's answer to it.

use mara::grammar::{self, Grammar};
use mara_engine::code::{
    CodeFile, CodeLayer, CodeLinks, LanguageKey, Location, MarkerKey, Named, NamedModule,
    NamedTest, Owner, ScannedFile, Syntax, SyntaxDeclaration, rename,
};
use mara_engine::config::{GrammarPin, Language, TestsPin};
use mara_engine::diagnostic::Diagnostic;
use mara_engine::document::DocumentKey;
use mara_engine::hash::Hash;
use mara_engine::schema::parse_schema;
use mara_engine::snapshot::{DocumentInput, ParsedFile, SnapshotInputs};
use mara_engine::work::WorkCounts;
use std::fmt::Write as _;
use std::io::{Read, Write};
use std::ops::Range;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator, Tree, WasmStore, wasmtime};

/// `extend`, `body_end` and `starts_line` of crates/mara/src/grammar.rs, which no crate exports.
mod private {
    use mara_engine::code::Syntax;
    use std::ops::Range;
    include!("private.rs");
}

/// A record's contents: numbers of four bytes, the lowest first, and texts and lists after their length.
struct Input<'a>(&'a [u8]);

impl<'a> Input<'a> {
    fn number(&mut self) -> usize {
        let (head, rest) = self.0.split_first_chunk().expect("a number");
        self.0 = rest;
        match u32::from_le_bytes(*head) {
            u32::MAX => usize::MAX,
            number => number as usize,
        }
    }
    fn bytes(&mut self) -> &'a [u8] {
        let length = self.number();
        let (bytes, rest) = self.0.split_at(length);
        self.0 = rest;
        bytes
    }
    fn text(&mut self) -> String {
        String::from_utf8(self.bytes().to_vec()).expect("UTF-8")
    }
    fn list<T>(&mut self, mut read: impl FnMut(&mut Input<'a>) -> T) -> Vec<T> {
        (0..self.number()).map(|_| read(self)).collect()
    }
    fn range(&mut self) -> Range<usize> {
        self.number()..self.number()
    }
    fn named(&mut self) -> Named {
        Named {
            name: self.text(),
            range: self.range(),
        }
    }
    fn syntax(&mut self) -> Syntax {
        Syntax {
            comments: self.list(Input::range),
            attributes: self.list(Input::range),
            declarations: self.list(|input| SyntaxDeclaration {
                name: input.text(),
                range: input.range(),
                parent_start: input.number().checked_sub(1),
            }),
            tests: self.list(|input| NamedTest {
                test: input.named(),
                derived: input.number() == 1,
            }),
            excluded: self.list(Input::range),
            namespaces: self.list(Input::named),
            modules: self.list(|input| NamedModule {
                module: input.named(),
                file: input.text(),
            }),
        }
    }
}

#[derive(Default)]
struct Output(Vec<u8>);

impl Output {
    fn number(&mut self, number: usize) {
        self.0
            .extend(u32::try_from(number).expect("a small file").to_le_bytes());
    }
    fn bytes(&mut self, bytes: &[u8]) {
        self.number(bytes.len());
        self.0.extend(bytes);
    }
    fn list<T>(
        &mut self,
        items: impl IntoIterator<Item = T, IntoIter: ExactSizeIterator>,
        mut write: impl FnMut(&mut Output, T),
    ) {
        let items = items.into_iter();
        self.number(items.len());
        items.for_each(|item| write(self, item));
    }
    fn range(&mut self, range: &Range<usize>) {
        self.number(range.start);
        self.number(range.end);
    }
    fn named(&mut self, named: &Named) {
        self.bytes(named.name.as_bytes());
        self.range(&named.range);
    }
    fn syntax(&mut self, syntax: &Syntax) {
        self.list(&syntax.comments, Output::range);
        self.list(&syntax.attributes, Output::range);
        self.list(&syntax.declarations, |out, each| {
            out.bytes(each.name.as_bytes());
            out.range(&each.range);
            out.number(each.parent_start.map_or(0, |start| start + 1));
        });
        self.list(&syntax.tests, |out, each| {
            out.named(&each.test);
            out.number(usize::from(each.derived));
        });
        self.list(&syntax.excluded, Output::range);
        self.list(&syntax.namespaces, Output::named);
        self.list(&syntax.modules, |out, each| {
            out.named(&each.module);
            out.bytes(each.file.as_bytes());
        });
    }
}

fn text(out: &mut String, text: &str) {
    write!(out, " {}[{text}]", text.len()).unwrap();
}

fn found(out: &mut String, syntax: &Syntax) {
    let ranges = |out: &mut String, name: &str, ranges: &[Range<usize>]| {
        out.push_str(name);
        ranges
            .iter()
            .for_each(|range| write!(out, " {}..{}", range.start, range.end).unwrap());
        out.push('\n');
    };
    let named = |out: &mut String, name: &str, named: &Named| {
        write!(out, "{name} {}..{}", named.range.start, named.range.end).unwrap();
        text(out, &named.name);
    };
    ranges(out, "comments", &syntax.comments);
    ranges(out, "attributes", &syntax.attributes);
    ranges(out, "excluded", &syntax.excluded);
    for each in &syntax.declarations {
        write!(out, "declares {}..{} ", each.range.start, each.range.end).unwrap();
        match each.parent_start {
            Some(start) => write!(out, "in {start}").unwrap(),
            None => out.push_str("at the root"),
        }
        text(out, &each.name);
        out.push('\n');
    }
    for each in &syntax.tests {
        named(out, "tests", &each.test);
        writeln!(out, " {}", each.derived).unwrap();
    }
    for each in &syntax.namespaces {
        named(out, "suite", each);
        out.push('\n');
    }
    for each in &syntax.modules {
        named(out, "module", &each.module);
        text(out, &each.file);
        out.push('\n');
    }
}

fn owner(out: &mut String, owner: Owner) {
    match owner {
        Owner::Line(line) => write!(out, " line {line}").unwrap(),
        Owner::File => out.push_str(" -"),
        Owner::Declaration(index) => write!(out, " {index}").unwrap(),
    }
}

fn markers(out: &mut String, file: &ScannedFile) {
    for marker in &file.markers {
        write!(out, "marker {}", marker.line).unwrap();
        if let Some(link) = &marker.link {
            text(out, &link.relation);
            text(out, &link.id);
            write!(out, " at {}", link.id_start).unwrap();
        }
        owner(out, marker.owner);
        let Location {
            line,
            declaration,
            last_line,
        } = file.location(marker.owner);
        write!(out, " is {line} to {}", last_line.unwrap_or(0)).unwrap();
        text(out, declaration.unwrap_or("-"));
        out.push('\n');
    }
}

fn scanned(out: &mut String, contents: &[u8], file: &ScannedFile, work: WorkCounts) {
    let kept = file
        .contents
        .as_deref()
        .map_or("none", |kept| match kept == contents {
            true => "all",
            false => "others",
        });
    write!(
        out,
        "scans {} lines {} keeps {kept}",
        work.code_scans, file.lines
    )
    .unwrap();
    if let Some(why) = &file.fallback {
        text(out, why);
    }
    out.push('\n');
    markers(out, file);
    out.push_str("owners");
    (0..=file.lines + 1).for_each(|line| owner(out, file.owner(line)));
    out.push('\n');
    let Some(outline) = &file.outline else { return };
    for each in &outline.declarations {
        write!(out, "declaration {} to {}", each.first_line, each.last_line).unwrap();
        text(out, &each.name);
        out.push('\n');
    }
    for each in &outline.tests {
        write!(
            out,
            "test {} to {} {} {}",
            each.first_line, each.last_line, each.occurrence, each.derived
        )
        .unwrap();
        text(out, &each.suite);
        text(out, &each.name);
        out.push('\n');
    }
    for each in &outline.modules {
        write!(out, "file {}", each.line).unwrap();
        text(out, &each.name);
        text(out, &each.file);
        out.push('\n');
    }
}

fn scan_syntax(out: &mut String, contents: &[u8], prefixes: &[String], syntax: &Syntax) {
    let mut work = WorkCounts::default();
    let file = ScannedFile::scan_syntax(contents, prefixes, syntax, &mut work);
    scanned(out, contents, &file, work);
}

/// A file that a host scans without a grammar, or whose grammar failed for a reason.
fn basic(input: &mut Input) -> (Vec<u8>, ScannedFile, WorkCounts) {
    let (contents, prefixes) = (input.bytes().to_vec(), input.list(Input::text));
    let mut work = WorkCounts::default();
    let file = match input.number() {
        0 => ScannedFile::scan(&contents, &prefixes, &mut work),
        _ => ScannedFile::fallback(&contents, &prefixes, input.text(), &mut work),
    };
    (contents, file, work)
}

/// Tests whose nodes end before their bodies, the ends of bodies, and nodes that must start their line.
fn bodies(out: &mut String, input: &mut Input) {
    let contents = input.bytes();
    let opened = input.list(Input::range);
    let closes = input.list(Input::range);
    let nodes = input.list(Input::range);
    let mut syntax = Syntax::default();
    for range in &opened {
        let name = String::from_utf8_lossy(&contents[range.clone()]).into_owned();
        syntax.declarations.push(SyntaxDeclaration {
            name: name.clone(),
            range: range.clone(),
            parent_start: None,
        });
        syntax.tests.push(NamedTest {
            test: Named {
                name,
                range: range.clone(),
            },
            derived: false,
        });
    }
    let indices = (0..opened.len()).map(|index| (index, index)).collect();
    syntax.excluded = (nodes.into_iter())
        .filter(|node| private::starts_line(contents, node.start))
        .collect();
    private::extend(&mut syntax, contents, indices, closes);
    found(out, &syntax);
}

/// A project of code files, of which each has markers of the basic level, a schema and items.
fn project(out: &mut String, input: &mut Input) {
    let files = input.list(|input| {
        let (path, pinned) = (input.text(), input.number() == 1);
        let (contents, file, _) = basic(input);
        let hash = Hash::of_bytes(&contents);
        let language = Language {
            name: String::new(),
            include: Vec::new(),
            prefixes: Vec::new(),
            grammar: None,
            tests: None,
            keep_pins: false,
        };
        let key = MarkerKey::new(LanguageKey::new(&language, None), hash);
        CodeFile {
            path,
            key,
            hash,
            scanned: Arc::new(file),
            pinned,
        }
    });
    let count = files.len();
    let fallbacks = input.list(|input| Diagnostic::error("c", "p", input.number(), input.text()));
    let schema = match input.number() {
        0 => None,
        _ => parse_schema(".mara/schema.toml", input.bytes()).0,
    };
    let mut document = String::from("# Items\n\n");
    let mut ids = Vec::new();
    let items = input.list(|input| (input.text(), input.list(Input::text)));
    for (index, (kind, of_item)) in items.iter().enumerate() {
        write!(document, "---\n\n<a id=\"01M7D8DZ2663WP3A0{index:09}\"></a>\n\n## T\n\n| Type | {kind} |\n| --- | --- |\n").unwrap();
        for id in of_item {
            writeln!(document, "| ID | {id} |").unwrap();
            ids.push(id.clone());
        }
        document.push_str("\nText.\n\n");
    }
    let mut work = WorkCounts::default();
    let input_file = DocumentInput {
        path: "a.mara.md".to_owned(),
        key: DocumentKey::new(Hash::of_bytes(document.as_bytes())),
        file: Arc::new(ParsedFile::parse(document.into_bytes(), &mut work)),
    };
    let snapshot =
        SnapshotInputs::new(vec![input_file], schema.map(Arc::new), None, None).build(&mut work);
    assert_eq!(snapshot.items().len(), items.len(), "every item is read");
    let layer = Arc::new(CodeLayer::new(files, Vec::new(), fallbacks));
    let links = CodeLinks::new(&snapshot, Arc::clone(&layer));
    for file in layer.files() {
        write!(
            out,
            "file {} {:?}",
            file.fell_back(),
            layer.file(&file.path)
        )
        .unwrap();
        text(out, &file.path);
        out.push('\n');
    }
    writeln!(out, "{:?}", layer.file("a/none")).unwrap();
    writeln!(out, "key {}", layer.key()).unwrap();
    layer
        .fallbacks
        .iter()
        .for_each(|each| writeln!(out, "{each}").unwrap());
    links
        .problems
        .iter()
        .for_each(|each| writeln!(out, "{each}").unwrap());
    for link in &links.links {
        write!(out, "link {} {} {}", link.file, link.marker, link.line).unwrap();
        owner(out, link.owner);
        text(out, &link.relation);
        writeln!(out, " {:?}", link.items).unwrap();
    }
    for item in 0..=items.len() {
        write!(out, "incoming {item}").unwrap();
        links
            .incoming(item)
            .for_each(|link| write!(out, " {}:{}", links.path(link), link.line).unwrap());
        out.push('\n');
    }
    for id in ids.iter().map(String::as_str).chain(["NO-ID"]) {
        text(out, id);
        links
            .naming(id)
            .for_each(|(path, line)| write!(out, " {path}:{line}").unwrap());
        out.push('\n');
    }
    for file in 0..=count {
        writeln!(out, "in {file} {}", links.in_file(file).len()).unwrap();
    }
    let (old, new) = (input.text(), input.text());
    match rename(&layer, &old, &new) {
        Ok(edits) => {
            for edit in edits {
                out.push_str("renames");
                text(out, &edit.path);
                out.push(' ');
                // In hexadecimal digits, since a file can hold bytes that are no UTF-8.
                (edit.contents.iter()).for_each(|byte| write!(out, "{byte:02x}").unwrap());
                out.push('\n');
            }
        }
        Err(path) => writeln!(out, "refused {path}").unwrap(),
    }
}

fn answer(input: &[u8]) -> Vec<u8> {
    let (mut all, mut rest) = (Vec::new(), input);
    while let [kind, a, b, c, d, more @ ..] = rest {
        let (contents, after) = more.split_at(u32::from_le_bytes([*a, *b, *c, *d]) as usize);
        rest = after;
        let (mut out, mut input) = (String::new(), Input(contents));
        match kind {
            b's' => {
                let (contents, prefixes) = (input.bytes(), input.list(Input::text));
                scan_syntax(&mut out, contents, &prefixes, &input.syntax());
            }
            b'b' => {
                let (contents, file, work) = basic(&mut input);
                scanned(&mut out, &contents, &file, work);
            }
            b'e' => bodies(&mut out, &mut input),
            b'l' => project(&mut out, &mut input),
            _ => panic!("no record of kind {kind}"),
        }
        all.extend(out.as_bytes());
        all.push(0xff);
    }
    all
}

/// The kinds of nodes that Mara may take for comments, attributes and tags. The answer to a record shows
/// which of them it does.
const KINDS: &[&str] = &[
    "comment",
    "line_comment",
    "block_comment",
    "doc_comment",
    "attribute_item",
    "inner_attribute_item",
    "decorator",
    "annotation",
    "marker_annotation",
    "attribute_list",
    "start_tag",
    "self_closing_tag",
    "end_tag",
];

/// Every node of `tree` in document order that has one of `KINDS`: its kind, its range and how many of the
/// nodes after it are inside it.
fn nodes(out: &mut Output, tree: &Tree) {
    let mut listed: Vec<(&str, Range<usize>, usize)> = Vec::new();
    let mut open: Vec<Option<usize>> = Vec::new();
    let mut cursor = tree.walk();
    'tree: loop {
        let node = cursor.node();
        let listing = KINDS.contains(&node.kind());
        open.push(listing.then_some(listed.len()));
        if listing {
            listed.push((node.kind(), node.byte_range(), 0));
        }
        if cursor.goto_first_child() {
            continue;
        }
        loop {
            if let Some(index) = open.pop().expect("an open node") {
                listed[index].2 = listed.len() - index - 1;
            }
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                break 'tree;
            }
        }
    }
    out.list(listed, |out, (kind, range, inside)| {
        out.bytes(kind.as_bytes());
        out.range(&range);
        out.number(inside);
    });
}

/// One language: its grammar as Mara runs it, and once more to copy the nodes and captures from.
struct Reader {
    grammar: Arc<Grammar>,
    parser: Parser,
    query: Query,
}

struct Source {
    language: String,
    wasm: String,
    tags: String,
    tests: String,
    prefixes: Vec<String>,
    files: Vec<Vec<u8>>,
}

impl Reader {
    /// Stores the files of the grammar as `mara code add` does, and loads them.
    fn new(source: &Source) -> Reader {
        let read =
            |path: &str| std::fs::read(path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let (wasm, tags) = (read(&source.wasm), read(&source.tags));
        let tests = (!source.tests.is_empty()).then(|| read(&source.tests));
        let grammar = GrammarPin {
            version: "1".to_owned(),
            checksum: grammar::checksum(&wasm, &tags),
            repository: None,
            line: 1,
        };
        let pin = (tests.as_ref()).map(|tests| TestsPin {
            commit: "0".repeat(40),
            checksum: Hash::of_bytes(tests),
            line: 1,
        });
        let root = grammar::cache_root().expect("a cache");
        let write = |directory: &Path, name: &str, bytes: &[u8]| {
            std::fs::create_dir_all(directory).expect("a directory");
            std::fs::write(directory.join(name), bytes).expect("a file");
        };
        let directory = grammar::grammar_dir(&root, &source.language, &grammar);
        write(&directory, grammar::WASM_FILE, &wasm);
        write(&directory, grammar::TAGS_FILE, &tags);
        if let (Some(pin), Some(tests)) = (&pin, &tests) {
            write(
                &grammar::tests_dir(&root, &source.language, pin),
                grammar::TESTS_FILE,
                tests,
            );
        }
        let language = Language {
            name: source.language.clone(),
            include: Vec::new(),
            prefixes: Vec::new(),
            grammar: Some(grammar),
            tests: pin,
            keep_pins: false,
        };
        let grammar = grammar::get(&language)
            .expect("a pin")
            .unwrap_or_else(|why| panic!("{why}"));
        let name = match source.language.as_str() {
            "shell" => "bash",
            "lean" => "lean_lazy",
            name => name,
        };
        let mut store = WasmStore::new(&wasmtime::Engine::default()).expect("a store");
        let language = store.load_language(name, &wasm).expect("a grammar");
        let mut query = String::from_utf8(tags).expect("UTF-8");
        if let Some(tests) = tests {
            query = format!("{query}\n{}", String::from_utf8(tests).expect("UTF-8"));
        }
        let query = Query::new(&language, &query).expect("a query");
        let mut parser = Parser::new();
        parser.set_wasm_store(store).expect("a store");
        parser.set_language(&language).expect("a grammar");
        Reader {
            grammar,
            parser,
            query,
        }
    }

    /// The record of the nodes and captures of `contents` and Mara's answer, and the record of the same file
    /// with what Mara makes of them.
    fn read(&mut self, contents: &[u8], prefixes: &[String]) -> [Vec<u8>; 3] {
        let mut out = Output::default();
        out.bytes(contents);
        out.list(prefixes, |out, prefix| out.bytes(prefix.as_bytes()));
        let mut plain = Output(out.0.clone());
        out.list(self.query.capture_names(), |out, name| {
            out.bytes(name.as_bytes())
        });
        out.list(0..self.query.pattern_count(), |out, pattern| {
            out.list(self.query.property_settings(pattern), |out, setting| {
                out.bytes(setting.key.as_bytes())
            });
        });
        let tree = self.parser.parse(contents, None).expect("a tree");
        nodes(&mut out, &tree);
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&self.query, tree.root_node(), contents);
        let (mut count, mut held) = (0, Output::default());
        while let Some(found) = matches.next() {
            count += 1;
            held.number(found.pattern_index);
            held.list(found.captures(), |out, capture| {
                out.number(capture.index as usize);
                out.range(&capture.node.byte_range());
                out.number(
                    capture
                        .node
                        .parent()
                        .map_or(0, |parent| parent.start_byte() + 1),
                );
            });
        }
        out.number(count);
        out.0.extend(held.0);
        let syntax = self
            .grammar
            .parse(contents, "file")
            .expect("Mara reads the file");
        plain.syntax(&syntax);
        let mut answer = String::new();
        found(&mut answer, &syntax);
        scan_syntax(&mut answer, contents, prefixes, &syntax);
        [out.0, answer.into_bytes(), plain.0]
    }
}

/// The three of `Reader::read` for each file of each language, in order. A few languages at once.
fn events(input: &[u8]) -> Vec<u8> {
    let mut input = Input(input);
    let sources = input.list(|input| Source {
        language: input.text(),
        wasm: input.text(),
        tags: input.text(),
        tests: input.text(),
        prefixes: input.list(Input::text),
        files: input.list(|input| input.bytes().to_vec()),
    });
    let answers: Vec<Mutex<Output>> = sources.iter().map(|_| Mutex::default()).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(index) =
                    Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                        .filter(|index| *index < sources.len())
                {
                    let source = &sources[index];
                    let mut reader = Reader::new(source);
                    let mut out = answers[index].lock().expect("one writer");
                    for file in &source.files {
                        reader
                            .read(file, &source.prefixes)
                            .iter()
                            .for_each(|part| out.bytes(part));
                    }
                }
            });
        }
    });
    answers
        .into_iter()
        .flat_map(|out| out.into_inner().expect("no failure").0)
        .collect()
}

fn main() {
    let mut input = Vec::new();
    std::io::stdin()
        .read_to_end(&mut input)
        .expect("records on stdin");
    let all = match std::env::args().nth(1).as_deref() {
        Some("events") => events(&input),
        _ => answer(&input),
    };
    std::io::stdout().write_all(&all).expect("a reader");
}
