//! The answers of Mara's Rust code and of pulldown-cmark to the questions of docprobe.blood, byte for
//! byte. reference/markdown.mjs builds it in target/verify/ with the crate versions of Cargo.lock, beside
//! copies of `document.rs` and its modules, whose crate-private values it also prints.

#[allow(dead_code)]
mod document;
mod diagnostic {
    pub use mara_engine::diagnostic::*;
}
mod hash {
    pub use mara_engine::hash::*;
}
mod work {
    pub use mara_engine::work::*;
}

use document::{Document, Link, Node, ReferenceKind, Row, Zone};
use pulldown_cmark::{Alignment, CodeBlockKind, Event, LinkType, Options, Parser, Tag, TagEnd};
use std::cell::RefCell;
use std::io::{Read, Write};
use std::ops::Range;

/// FNV-1a.
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3)
    })
}

#[derive(Default)]
struct Out(String);

impl Out {
    fn name(&mut self, value: &str) {
        self.0.push_str(value);
        self.0.push(' ');
    }
    fn number(&mut self, value: usize) {
        self.name(&value.to_string());
    }
    fn text(&mut self, value: &str) {
        self.number(value.len());
        self.name(value);
    }
    fn flag(&mut self, value: bool) {
        self.name(if value { "yes" } else { "no" });
    }
    fn maybe(&mut self, value: Option<usize>) {
        match value {
            Some(value) => self.number(value),
            None => self.name("-"),
        }
    }
    fn span(&mut self, value: &Range<usize>) {
        self.number(value.start);
        self.number(value.end);
    }
    fn spans<'a>(&mut self, name: &str, values: impl IntoIterator<Item = &'a Range<usize>>) {
        self.name(name);
        values.into_iter().for_each(|value| self.span(value));
        self.line();
    }
    fn line(&mut self) {
        self.0.push('\n');
    }
}

fn end_name(tag: TagEnd) -> &'static str {
    match tag {
        TagEnd::Paragraph => "paragraph",
        TagEnd::Heading(_) => "heading",
        TagEnd::BlockQuote(_) => "quote",
        TagEnd::CodeBlock => "code-block",
        TagEnd::HtmlBlock => "html-block",
        TagEnd::List(_) => "list",
        TagEnd::Item => "item",
        TagEnd::FootnoteDefinition => "footnote",
        TagEnd::Table => "table",
        TagEnd::TableHead => "head",
        TagEnd::TableRow => "row",
        TagEnd::TableCell => "cell",
        TagEnd::Emphasis => "emphasis",
        TagEnd::Strong => "strong",
        TagEnd::Strikethrough => "strikethrough",
        TagEnd::Link => "link",
        TagEnd::Image => "image",
        _ => unreachable!("Mara does not turn {tag:?} on"),
    }
}

fn push_content(out: &mut Out, event: &Event<'_>) {
    let leaf = |out: &mut Out, name, text: &str| {
        out.name(name);
        out.text(text);
    };
    match event {
        Event::End(tag) => {
            out.name(end_name(*tag));
            out.name("end");
        }
        Event::Start(tag) => {
            out.name(end_name(tag.to_end()));
            match tag {
                Tag::Heading { level, .. } => out.number(*level as usize),
                Tag::List(start) => out.maybe(start.map(|start| start as usize)),
                Tag::FootnoteDefinition(label) => out.text(label),
                Tag::Table(columns) => {
                    let letters = columns.iter().map(|column| match column {
                        Alignment::None => '-',
                        Alignment::Left => 'l',
                        Alignment::Center => 'c',
                        Alignment::Right => 'r',
                    });
                    out.text(&letters.collect::<String>());
                }
                Tag::CodeBlock(kind) => match kind {
                    CodeBlockKind::Fenced(info) => {
                        out.flag(true);
                        out.text(info);
                    }
                    CodeBlockKind::Indented => {
                        out.flag(false);
                        out.text("");
                    }
                },
                Tag::Link {
                    link_type,
                    dest_url,
                    title,
                    id,
                }
                | Tag::Image {
                    link_type,
                    dest_url,
                    title,
                    id,
                } => {
                    out.name(match link_type {
                        LinkType::Inline => "inline",
                        LinkType::Reference => "reference",
                        LinkType::Collapsed => "collapsed",
                        LinkType::Shortcut => "shortcut",
                        LinkType::Autolink => "autolink",
                        LinkType::Email => "email",
                        _ => unreachable!("Mara resolves no unknown link"),
                    });
                    out.text(dest_url);
                    out.text(title);
                    out.text(id);
                }
                _ => {}
            }
        }
        Event::Text(text) => leaf(out, "text", text),
        Event::Code(text) => leaf(out, "code", text),
        Event::Html(text) => leaf(out, "html", text),
        Event::InlineHtml(text) => leaf(out, "inline-html", text),
        Event::FootnoteReference(label) => leaf(out, "note", label),
        Event::SoftBreak => out.name("soft"),
        Event::HardBreak => out.name("hard"),
        Event::Rule => out.name("rule"),
        Event::TaskListMarker(checked) => {
            out.name("task");
            out.number(usize::from(*checked));
        }
        _ => unreachable!("Mara does not turn {event:?} on"),
    }
}

fn push_events(out: &mut Out, source: &str) {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS;
    let mut events = Parser::new_ext(source, options).into_offset_iter();
    while let Some((event, span)) = events.next() {
        out.span(&span);
        push_content(out, &event);
        if let Event::Start(Tag::Link { link_type, id, .. } | Tag::Image { link_type, id, .. }) = &event
            && let LinkType::Reference | LinkType::Collapsed | LinkType::Shortcut = link_type
            && let Some(definition) = events.reference_definitions().get(id)
        {
            out.span(&definition.span);
        }
        out.line();
    }
    let definitions = events.reference_definitions().iter();
    let mut definitions: Vec<_> = definitions.map(|(_, each)| each.span.clone()).collect();
    definitions.sort_by_key(|span| span.start);
    out.spans("definitions", &definitions);
}

fn push_link(out: &mut Out, link: &Link) {
    out.name("link");
    out.text(&link.text);
    out.text(&link.path);
    match &link.fragment {
        Some(fragment) => out.text(fragment),
        None => out.name("-"),
    }
    out.span(&link.span);
    out.number(link.line);
    out.flag(document::has_scheme(&link.path));
    out.line();
}

fn push_row(out: &mut Out, row: &Row) {
    out.name("row");
    for text in [&row.key, &row.name, &row.value, &row.text] {
        out.text(text);
    }
    out.number(row.line);
    out.span(&row.span);
    out.span(&row.value_span);
    out.line();
    if let Some(link) = &row.link {
        push_link(out, link);
    }
}

fn push_document(out: &mut Out, source: &str, document: &Document) {
    for item in &document.items {
        out.name("item");
        out.text(&item.mid);
        out.text(&item.title);
        out.text(&item.kind());
        out.span(&item.span);
        out.number(item.region_end);
        out.number(item.line);
        out.number(item.end_line);
        out.span(&item.lead);
        out.span(&item.table);
        out.span(&item.body);
        out.line();
        item.rows.iter().for_each(|row| push_row(out, row));
        item.mentions.iter().for_each(|link| push_link(out, link));
    }
    for unit in &document.units {
        out.name("unit");
        match &unit.heading {
            Some(heading) => out.text(heading),
            None => out.name("-"),
        }
        out.span(&unit.span);
        out.number(unit.line);
        out.span(&unit.mentions);
        out.line();
    }
    document.mentions.iter().for_each(|link| push_link(out, link));
    for word in &document.words {
        out.name("word");
        out.text(&word.text);
        for posting in &word.postings {
            let (node, index) = match posting.node {
                Node::Item(index) => ("item", index),
                Node::Unit(index) => ("unit", index),
            };
            out.name(node);
            out.number(index);
            out.number(match posting.zone {
                Zone::Id => 0,
                Zone::Title => 1,
                Zone::Heading => 2,
                Zone::Metadata => 3,
                Zone::Body => 4,
            });
            out.number(posting.at as usize);
        }
        out.line();
    }
    out.spans("blocks", &document.blocks);
    out.spans("definitions", &document.definitions);
    for reference in &document.references {
        out.name(match reference.kind {
            ReferenceKind::Link => "link",
            ReferenceKind::Image => "image",
            ReferenceKind::Footnote => "note",
        });
        out.span(&reference.span);
        out.maybe(reference.inline_close);
        out.text(&reference.destination);
        out.text(&reference.title);
        if let Some(definition) = &reference.definition {
            out.span(definition);
        }
        out.number(document::url_path_and_suffix(&reference.destination).0.len());
        out.line();
    }
    let mut first: Vec<_> = document.footnotes.first.iter().collect();
    first.sort_by_key(|(start, _)| **start);
    for (start, note) in first {
        out.name("first");
        out.number(*start);
        out.number(note.matches);
        out.span(&note.events);
        out.span(&note.references);
        out.line();
    }
    for event in &document.footnotes.events {
        push_content(out, event);
        out.line();
    }
    for region in &document.anchorless {
        out.name("anchorless");
        out.span(&region.span);
        out.span(&region.heading);
        out.number(region.line);
        out.line();
        region.rows.iter().for_each(|row| push_row(out, row));
    }
    out.name("unseparated");
    document.unseparated.iter().for_each(|at| out.number(*at));
    out.line();
    for problem in document.diagnostics("a.md") {
        out.0.push_str(&format!("{problem}\n"));
    }
    if let Some(problem) = document.refusal("a.md") {
        out.0.push_str(&format!("refused {problem}\n"));
    }
    // Refusing every offset makes it name each of them.
    let offsets = RefCell::new(Vec::new());
    document.ambiguous_html(|offset| {
        offsets.borrow_mut().push(offset);
        false
    });
    for offset in offsets.into_inner() {
        out.number(offset);
        let found = document.ambiguous_html(|at| at == offset);
        out.number(found.expect("an ending at its own offset").0);
    }
    push_boundaries(out, source, document);
}

fn push_boundaries(out: &mut Out, source: &str, document: &Document) {
    out.name("boundaries");
    for pair in document.blocks.windows(2).take(8) {
        let gap = pair[0].end..pair[1].start;
        if gap.end < gap.start {
            continue;
        }
        for at in gap.start..=gap.end.min(gap.start + 48) {
            if source.is_char_boundary(at) {
                let whole = document.definition_boundary(source, gap.clone(), at);
                out.0.push(if whole { '1' } else { '0' });
            }
        }
    }
    out.line();
}

fn push_lines(out: &mut Out, source: &str) {
    out.number(document::line_count(source));
    let (start, anchors) = document::front_matter(source);
    out.number(start);
    for (mid, offset) in anchors {
        out.text(mid);
        out.number(offset);
    }
    let mut at = 0;
    for line in document::lines(source).take(8) {
        at += line.len();
        out.number(at);
        out.flag(document::is_blank(line));
        let trimmed = line.trim_matches([' ', '\t', '\r', '\n']);
        let mid = trimmed
            .strip_prefix("<a id=\"")
            .and_then(|rest| rest.strip_suffix("\"></a>"));
        out.flag(mid.is_some_and(document::is_mid));
    }
}

fn answer(record: &[u8]) -> String {
    let mut out = Out::default();
    let source = std::str::from_utf8(record).unwrap_or_default();
    push_events(&mut out, source);
    out.flag(Parser::new(source).next().is_none());
    let mut work = work::WorkCounts::default();
    push_document(&mut out, source, &document::parse(record, &mut work));
    out.number(work.parses as usize);
    push_lines(&mut out, source);
    out.0
}

fn main() {
    let full = std::env::args().len() > 1;
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input).expect("records on stdin");
    let mut rest = &input[..];
    let mut out = Vec::new();
    // A record on which the Rust code panics has no answer.
    std::panic::set_hook(Box::new(|_| {}));
    while let Some((size, tail)) = rest.split_first_chunk::<4>() {
        let (record, tail) = tail.split_at(u32::from_le_bytes(*size) as usize);
        rest = tail;
        let answer = std::panic::catch_unwind(|| answer(record));
        let answer = answer.unwrap_or_else(|_| "panic".to_owned());
        if full {
            out.extend(u32::try_from(answer.len()).expect("a short answer").to_le_bytes());
            out.extend(answer.as_bytes());
        } else {
            out.extend(digest(answer.as_bytes()).to_le_bytes());
        }
    }
    std::io::stdout().write_all(&out).expect("a reader");
}
