//! Tests of the read operations below every host.

use pulldown_cmark::Options;

use super::distance::within;
use super::*;
use crate::paging::PAGE_BYTES;
use crate::snapshot::edits_allowed;
use crate::snapshot::tests;

const A: &str = "01M7D8DZ2663WP3A037SR2HJH2";

const SCHEMA: &str = "format_version = 1\nstatuses = [\"draft\", \"accepted\"]\n\n\
    [types.requirement]\nid_prefix = \"REQ-\"\ndescription = \"A requirement.\"\n\n\
    [types.requirement.fields.priority]\nkind = \"enum\"\nvalues = [\"high\", \"low\"]\n\n\
    [types.requirement.fields.owner]\nkind = \"text\"\nrequired = true\nrepeatable = true\n\n\
    [relations.satisfies]\ninverse = \"satisfied_by\"\ndescription = \"Satisfies.\"\n\
    targets = { requirement = [\"requirement\"], code = [\"requirement\"] }\nacyclic = true\n";

fn item(mid: &str, id: &str, title: &str, rows: &str, body: &str) -> String {
    format!(
        "<a id=\"{mid}\"></a>\n\n### {title}\n\n| Type | Requirement |\n| --- | --- |\n\
         | ID | {id} |\n| Status | Draft |\n{rows}\n{body}\n"
    )
}

fn snapshot(documents: &[(&str, String)]) -> Snapshot {
    tests::snapshot(documents, Some(tests::schema(SCHEMA)))
}

fn documents(snapshot: &Snapshot) -> Documents<'_> {
    Documents {
        snapshot,
        diagnostics: &[],
    }
}

#[test]
fn counts_edits_as_optimal_string_alignment() {
    let chars = |text: &str| -> Vec<char> { text.chars().collect() };
    let within = |a: &str, b: &str, max: usize| within(&chars(a), &chars(b), max);
    assert!(within("cache", "cache", 0));
    assert!(within("cache", "cachd", 1));
    assert!(within("cache", "cahce", 1), "a swap is one edit");
    assert!(within("cache", "cach", 1));
    assert!(within("cache", "caches", 1));
    assert!(!within("cache", "cxxhe", 1));
    assert!(within("cache", "cxxhe", 2));
    assert!(
        !within("ca", "abc", 2),
        "no edit of a swapped pair: optimal string alignment"
    );
    assert!(within("", "ab", 2) && !within("", "abc", 2));
    assert!(within("ab", "", 2) && !within("abc", "", 2));
    let long: String = "x".repeat(5000);
    assert!(within(&long, &format!("{long}y"), 1));
    assert!(within("äöü", "äöu", 1), "characters, not bytes");
    assert_eq!(
        (1..=20).map(edits_allowed).collect::<Vec<_>>(),
        [0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0]
    );
}

/// SplitMix64, for seeded test vocabularies.
fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[test]
fn search_matches_exactly_the_words_that_the_rule_allows() {
    // Words over a small alphabet, so that many are within an edit or two of each other, of 1 to
    // 24 characters, with words one and two edits from long ones around the 18-character limit.
    let mut state = 11;
    let mut random = |length: usize| -> String {
        (0..length)
            .map(|_| ['a', 'b', 'c'][(splitmix(&mut state) % 3) as usize])
            .collect()
    };
    let mut vocabulary = std::collections::BTreeSet::new();
    for length in 1..=24 {
        for _ in 0..12 {
            vocabulary.insert(random(length));
        }
    }
    for length in 15..=21 {
        let base: Vec<char> = random(length).chars().collect();
        let at = length / 2;
        let mut variants = vec![base.clone()];
        let mut substituted = base.clone();
        substituted[at] = 'd';
        variants.push(substituted.clone());
        substituted[at + 2] = 'd';
        variants.push(substituted);
        let mut deleted = base.clone();
        deleted.remove(at);
        variants.push(deleted.clone());
        deleted.remove(at);
        variants.push(deleted);
        let mut inserted = base.clone();
        inserted.insert(at, 'd');
        variants.push(inserted.clone());
        inserted.insert(0, 'd');
        variants.push(inserted);
        let mut swapped = base;
        swapped.swap(at, at + 1);
        variants.push(swapped.clone());
        swapped.swap(1, 2);
        variants.push(swapped);
        vocabulary.extend(
            variants
                .into_iter()
                .map(|chars| chars.into_iter().collect::<String>()),
        );
    }
    let words: Vec<String> = vocabulary.into_iter().collect();
    // Each word in a narrative unit of its own, at line 1 + 4 × its index.
    let text = words.join("\n\n---\n\n");
    let snapshot = snapshot(&[("docs/w.mara.md", text)]);
    let documents = documents(&snapshot);
    let chars = |word: &str| -> Vec<char> { word.chars().collect() };
    let mut comparisons = 0;
    for query in words.iter().filter(|word| word.len() >= 3) {
        let query_chars = chars(query);
        // The rule of REQ-TYPO-TOLERANT-SEARCH, written here apart from the code.
        let edits = match query_chars.len() {
            4..=7 => 1,
            8..=18 => 2,
            _ => 0,
        };
        let expected: Vec<&str> = words
            .iter()
            .map(String::as_str)
            .filter(|word| {
                *word == query || (edits > 0 && within(&query_chars, &chars(word), edits))
            })
            .collect();
        comparisons += words.len();
        let mut found: Vec<&str> = Vec::new();
        let mut cursor = None;
        loop {
            let paging = Paging {
                limit: 100,
                cursor: cursor.as_ref(),
            };
            let page = search(&documents, query, &Filters::default(), &paging).unwrap();
            found.extend(
                page.records
                    .iter()
                    .map(|hit| words[(hit.node.location().1 - 1) / 4].as_str()),
            );
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }
        found.sort_unstable();
        assert_eq!(
            found,
            expected,
            "{query} ({} characters, {edits} edits)",
            query_chars.len()
        );
    }
    assert!(comparisons > 50_000, "{comparisons} comparisons");
}

#[test]
fn get_cuts_a_large_node_into_portions_that_concatenate_to_it() {
    let long_value = "v".repeat(PAGE_BYTES + 10);
    let long_line = "\"quoted\" ".repeat(PAGE_BYTES / 4);
    let body = format!("{long_line}\nshort line\n{}", "line of text\n".repeat(9000));
    let text = item(
        A,
        "REQ-BIG",
        "Big",
        &format!("| Owner | {long_value} |\n"),
        &body,
    );
    let snapshot = snapshot(&[("docs/a.mara.md", text)]);
    let documents = documents(&snapshot);
    let (mut rows, mut content, mut cursor) = (Vec::<RowPart>::new(), String::new(), None);
    let mut pages = 0;
    loop {
        let portion = get(&documents, "REQ-BIG", cursor.as_ref()).unwrap();
        assert!(portion.json.len() <= PAGE_BYTES);
        if !content.is_empty() || !portion.content.is_empty() {
            assert!(
                portion.rows.is_empty() || content.is_empty(),
                "rows come first"
            );
        }
        for part in portion.rows {
            match rows.last_mut() {
                Some(last) if last.partial => {
                    assert_eq!((&part.key, part.line), (&last.key, last.line));
                    last.value.push_str(&part.value);
                    last.partial = part.partial;
                }
                _ => rows.push(part),
            }
        }
        content.push_str(&portion.content);
        pages += 1;
        match portion.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    assert!(pages > 3);
    let expected = [
        ("Type", "Requirement", 5),
        ("ID", "REQ-BIG", 7),
        ("Status", "Draft", 8),
        ("Owner", &long_value, 9),
    ];
    let expected = expected.map(|(key, value, line)| RowPart {
        key: key.to_owned(),
        value: value.to_owned(),
        line,
        partial: false,
    });
    assert_eq!(rows, expected);
    let contents = std::str::from_utf8(&snapshot.documents()[0].file.contents).unwrap();
    assert_eq!(content, &contents[snapshot.item(0).body.clone()]);
}

#[test]
fn words_that_share_a_hash_slow_only_their_lookups_and_still_match_by_the_rule() {
    // Nine-letter words built to share one hash of the vocabulary index (short vectors of the
    // lattice of its polynomial hash modulo 2^64), and words one and two edits from the first.
    let colliding = [
        "怀急恊息悔悹惞愃愨",
        "怅怭怓怳悐恼悏愒惯",
        "怈怜恠恃惁悀愓悳愦",
        "怍怤怩怇悽恃惄惂惭",
        "怞忝恷怸悵悘愆愭愲",
        "怣忥恀忼悱恛悷愼惹",
        "怦忔悍怌惢恟愻惝愰",
        "怫応恖忐惞怢惬惬惷",
    ];
    let mut words: Vec<String> = colliding.iter().map(|w| (*w).to_owned()).collect();
    let first: Vec<char> = colliding[0].chars().collect();
    let mut one = first.clone();
    one[4] = '一';
    let mut two = one.clone();
    two.swap(0, 1);
    let mut shorter = first;
    shorter.remove(8);
    words.extend([one, two, shorter].map(|chars| chars.into_iter().collect::<String>()));
    words.push("unrelated".to_owned());
    let text = words.join("\n\n---\n\n");
    let snapshot = snapshot(&[("docs/w.mara.md", text)]);
    let chars = |word: &str| -> Vec<char> { word.chars().collect() };
    // They collide: every one is a candidate of every other's lookup.
    let index = snapshot.spellings(2);
    for word in colliding {
        let candidates = index.candidates(&chars(word));
        assert!(
            colliding.iter().all(|w| candidates.contains(w)),
            "{word}: {candidates:?}"
        );
        assert!(
            !candidates.contains(&"unrelated"),
            "{word} finds a word that shares no hash with it"
        );
    }
    assert_eq!(index.candidates(&chars("unrelated")), ["unrelated"]);
    // Search still returns exactly the words within two edits.
    let documents = documents(&snapshot);
    for query in &words {
        let expected: Vec<&str> = words
            .iter()
            .map(String::as_str)
            .filter(|word| within(&chars(query), &chars(word), 2))
            .collect();
        let page = search(&documents, query, &Filters::default(), &Paging::default()).unwrap();
        let mut found: Vec<&str> = page
            .records
            .iter()
            .map(|hit| words[(hit.node.location().1 - 1) / 4].as_str())
            .collect();
        found.sort_unstable();
        let mut expected = expected;
        expected.sort_unstable();
        assert_eq!(found, expected, "{query}");
    }
}

/// The Markdown that these tests have `pulldown-cmark` read.
const OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_FOOTNOTES)
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS);

/// What `pulldown-cmark` renders of `range` of `text`, with a space where the parser ends a
/// word: a break, inline HTML and the edges of a block.
fn rendered(text: &str, range: std::ops::Range<usize>) -> String {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};
    let inline = |tag: &Tag<'_>| {
        matches!(
            tag,
            Tag::Emphasis | Tag::Strong | Tag::Strikethrough | Tag::Link { .. } | Tag::Image { .. }
        )
    };
    let inline_end = |tag: &TagEnd| {
        matches!(
            tag,
            TagEnd::Emphasis
                | TagEnd::Strong
                | TagEnd::Strikethrough
                | TagEnd::Link
                | TagEnd::Image
        )
    };
    let mut out = String::new();
    for (event, span) in Parser::new_ext(text, OPTIONS).into_offset_iter() {
        if span.start < range.start || span.end > range.end {
            continue;
        }
        match event {
            Event::Text(t) | Event::Code(t) => out.push_str(&t),
            Event::Start(tag) if !inline(&tag) => out.push(' '),
            Event::End(tag) if !inline_end(&tag) => out.push(' '),
            Event::SoftBreak | Event::HardBreak | Event::InlineHtml(_) | Event::Html(_) => {
                out.push(' ')
            }
            _ => {}
        }
    }
    out
}

#[test]
fn indexed_text_is_what_the_markdown_parser_renders_with_offsets_in_the_source() {
    use crate::document::{Node, Zone, words};
    use std::collections::{BTreeMap, BTreeSet};
    // Each construct, whether it runs over lines, and the words that do not start where the
    // source first spells them, each with the source from where it does: a word that starts in
    // an entity, a word in a code span over lines, and a word that a label spells before the text.
    type Construct = (&'static str, bool, &'static [(&'static str, &'static str)]);
    let constructs: &[Construct] = &[
        ("plain words here", false, &[]),
        (
            "*em* and **strong** and _under_ and __double__ and ~~struck~~",
            false,
            &[],
        ),
        (
            "an [inline link](https://x.test/destination) here",
            false,
            &[],
        ),
        (
            "a [reference link][r] and [r][] and [shortcut] here",
            false,
            &[("r", "r][] and")],
        ),
        (
            "an <https://auto.test/path> and <mail@auto.test> here",
            false,
            &[],
        ),
        ("an ![image alt](https://x.test/i.png) here", false, &[]),
        (
            "`one` and ``two `tick` two`` and ```three``three```",
            false,
            &[],
        ),
        ("` spaced ` and `   ` and ` a\\|needle `", false, &[]),
        (
            "x` a\nb `y and `aaaa\nbbbb` tail",
            true,
            &[
                ("xa", "x`"),
                ("by", "` a"),
                ("aaaa", "`aaaa"),
                ("bbbb", "`aaaa"),
            ],
        ),
        (
            "three `a1\nb2\nc3` lines",
            true,
            &[("a1", "`a1"), ("b2", "`a1"), ("c3", "`a1")],
        ),
        (
            "`\nnewline first `",
            true,
            &[("newline", "`"), ("first", "`")],
        ),
        (
            "`a\n spaced second`",
            true,
            &[("a", "`a"), ("spaced", "`a"), ("second", "`a")],
        ),
        (
            "caf&eacute; &#233;t&#xe9; &amp; done",
            false,
            &[("café", "caf&eacute;"), ("été", "&#233;")],
        ),
        ("\\*not em\\* and \\[bracket\\] and a\\|pipe", false, &[]),
        ("soft\nbreak and *emphasised\nwrapped* words", true, &[]),
        (
            "hard  \nbreak and *hard  \nwrapped* and back\\\nslash",
            true,
            &[],
        ),
        ("[link\ntext over lines](https://x.test/d) tail", true, &[]),
        ("<span title=\"t\">inline html</span> tail", false, &[]),
        ("<span\ntitle=\"x\">wrapped html</span> tail", true, &[]),
    ];
    let zones = [
        "title",
        "heading",
        "metadata",
        "body",
        "list",
        "quote",
        "narrative",
        "lead",
    ];
    for nl in ["\n", "\r\n", "\r"] {
        let mut text = String::new();
        // Case number, zone, construct, its words that start elsewhere, the snippet's range, and
        // the words of its zone that the template adds.
        let mut cases = Vec::new();
        let mut n = 0u32;
        for zone in zones {
            for &(construct, lines, moved) in constructs {
                if lines && matches!(zone, "title" | "heading" | "metadata") {
                    continue;
                }
                n += 1;
                let indent = match zone {
                    "list" => format!("{nl}  "),
                    "quote" => format!("{nl}> "),
                    _ => nl.to_owned(),
                };
                let snippet = construct.replace('\n', &indent);
                let id = format!("REQ-C{n}");
                let head = |title: &str| {
                    format!(
                        "<a id=\"{}\"></a>{nl}{nl}### {title}{nl}{nl}| Type | Requirement |{nl}\
                         | --- | --- |{nl}| ID | {id} |{nl}| Status | Draft |{nl}",
                        mid(n)
                    )
                };
                let (before, after, fixed): (String, String, &[&str]) = match zone {
                    "title" => (head(""), String::new(), &[]),
                    "heading" => (format!("{}{nl}#### ", head("Plain")), String::new(), &[]),
                    "metadata" => (
                        format!("{}| Owner | ", head("Plain")),
                        format!(" |{nl}{nl}Body text."),
                        &["requirement", "draft"],
                    ),
                    "body" => (format!("{}{nl}", head("Plain")), String::new(), &[]),
                    "list" => (format!("{}{nl}- ", head("Plain")), String::new(), &[]),
                    "quote" => (format!("{}{nl}> ", head("Plain")), String::new(), &[]),
                    "narrative" => (String::new(), String::new(), &[]),
                    _ => (
                        format!("before <a id=\"{}\"></a> ", mid(n)),
                        String::new(),
                        &["body", "text"],
                    ),
                };
                if n > 1 {
                    text.push_str(&format!("{nl}{nl}---{nl}{nl}"));
                }
                if zone == "title" {
                    // The heading is the snippet.
                    let start_of = text.len() + before.find("### ").unwrap() + 4;
                    text.push_str(&before.replacen("### ", &format!("### {snippet}"), 1));
                    text.push_str(&format!("{nl}Body text."));
                    cases.push((
                        n,
                        zone,
                        construct,
                        moved,
                        start_of..start_of + snippet.len(),
                        vec![],
                    ));
                    continue;
                }
                text.push_str(&before);
                // After a merged anchor the parser's text starts with the space before the
                // snippet.
                let start = text.len() - usize::from(zone == "lead");
                text.push_str(&snippet);
                let end = text.len();
                text.push_str(&after);
                if zone == "lead" {
                    text.push_str(&format!("{nl}{nl}### Plain{nl}{nl}| Type | Requirement |{nl}| --- | --- |{nl}| ID | {id} |{nl}| Status | Draft |{nl}{nl}Body text."));
                }
                cases.push((n, zone, construct, moved, start..end, fixed.to_vec()));
            }
        }
        text.push_str(&format!(
            "{nl}{nl}---{nl}{nl}[r]: https://x.test/r{nl}[shortcut]: https://x.test/s{nl}"
        ));
        // The parser reads a lone CR as LF; `pulldown-cmark` sees that text.
        let parsed = if nl == "\r" {
            text.replace('\r', "\n")
        } else {
            text.clone()
        };
        let snapshot = snapshot(&[("docs/c.mara.md", text.clone())]);
        let documents = documents(&snapshot);
        let line_of = |at: usize| 1 + text[..at].matches(nl).count();
        for (n, zone, construct, moved, range, fixed) in cases {
            let case = format!("{zone}, {construct:?}, {nl:?}");
            let node = match zone {
                "narrative" => {
                    let units = &snapshot.documents()[0].file.document.units;
                    let local = units
                        .iter()
                        .position(|u| u.span.contains(&range.start))
                        .unwrap_or_else(|| panic!("{case}: no unit"));
                    Node::Unit(snapshot.documents()[0].units.start + local)
                }
                _ => Node::Item(snapshot.items_with_id(&format!("REQ-C{n}"))[0]),
            };
            let zone_of = match zone {
                "title" => Zone::Title,
                "heading" => Zone::Heading,
                "metadata" => Zone::Metadata,
                _ => Zone::Body,
            };
            // The words indexed in the zone are those of what the parser rendered.
            let snippet: BTreeSet<String> = words(&rendered(&parsed, range.clone())).collect();
            let mut expected = snippet.clone();
            expected.extend(fixed.iter().map(|w| (*w).to_owned()));
            let mut postings: BTreeMap<String, Vec<(Zone, usize)>> = BTreeMap::new();
            for word in &snapshot.documents()[0].file.document.words {
                let list = snapshot.postings(&word.text);
                for posting in list.iter().filter(|p| p.node == node) {
                    postings
                        .entry(word.text.clone())
                        .or_default()
                        .push((posting.zone, posting.at as usize));
                }
            }
            let indexed: BTreeSet<String> = postings
                .iter()
                .filter(|(_, list)| list.iter().any(|(z, _)| *z == zone_of))
                .map(|(word, _)| word.clone())
                .collect();
            assert_eq!(indexed, expected, "{case}");
            // The posting of a word of the snippet points at its first occurrence there, and every
            // other one at its word in the line of the node's template that holds its zone.
            let own = match node {
                Node::Item(item) => snapshot.item(item).span.clone(),
                Node::Unit(unit) => snapshot.unit(unit).span.clone(),
            };
            let id_row = format!("| ID | REQ-C{n} |");
            let anchor = format!("<a id=\"{}\"></a>", mid(n));
            for (word, list) in &postings {
                for &(posted, at) in list {
                    if posted == zone_of && snippet.contains(word) {
                        let source = &text[range.clone()];
                        let first = match moved.iter().find(|(name, _)| name == word) {
                            Some((_, from)) => source.find(from),
                            None => (source.match_indices(word.as_str()))
                                .map(|(at, _)| at)
                                .find(|&at| spelled(source, at) == word),
                        };
                        assert_eq!(
                            Some(at),
                            first.map(|first| range.start + first),
                            "{case}: {word}"
                        );
                    } else {
                        assert_eq!(spelled(&text, at).to_lowercase(), *word, "{case}: {at}");
                        let start = text[..at].rfind(['\n', '\r']).map_or(0, |end| end + 1);
                        let line = text[start..].lines().next().unwrap();
                        let line = line.split('\r').next().unwrap();
                        let placed = match posted {
                            Zone::Id => line == id_row || line.contains(&anchor),
                            Zone::Title => line == "### Plain",
                            Zone::Metadata => {
                                ["| Type | Requirement |", "| Status | Draft |"].contains(&line)
                            }
                            Zone::Body => line == "Body text.",
                            Zone::Heading => false,
                        };
                        assert!(
                            placed && own.contains(&at),
                            "{case}: {word} of {posted:?} in {line:?}"
                        );
                    }
                }
                // The excerpt for the word is the line of its first occurrence in the node.
                let first_at = list.iter().map(|&(_, at)| at).min().unwrap();
                let (path, line) = node_location(&snapshot, node);
                let mut cursor = None;
                let hit = loop {
                    let paging = Paging {
                        limit: 100,
                        cursor: cursor.as_ref(),
                    };
                    let page = search(&documents, word, &Filters::default(), &paging).unwrap();
                    let at = (path.as_str(), line);
                    let found = page
                        .records
                        .into_iter()
                        .find(|hit| hit.node.location() == at);
                    match (found, page.next_cursor) {
                        (Some(hit), _) => break Some(hit),
                        (None, Some(next)) => cursor = Some(next),
                        (None, None) => break None,
                    }
                };
                let hit = hit.unwrap_or_else(|| panic!("{case}: {word} finds the node"));
                assert_eq!(
                    hit.excerpt.line,
                    line_of(first_at),
                    "{case}: {word}: {:?}",
                    hit.excerpt.text
                );
            }
            // A metadata value's text is what the parser rendered of its cell.
            if zone == "metadata" {
                let Node::Item(item) = node else {
                    unreachable!()
                };
                let row = snapshot
                    .item(item)
                    .rows
                    .iter()
                    .find(|row| row.name == "owner")
                    .unwrap();
                let cell = rendered(&parsed, range);
                assert_eq!(
                    row.text,
                    cell.split_whitespace().collect::<Vec<_>>().join(" "),
                    "{case}"
                );
            }
        }
    }
}

/// The path and line of `node`.
fn node_location(snapshot: &Snapshot, node: crate::document::Node) -> (String, usize) {
    use crate::document::Node;
    match node {
        Node::Item(item) => {
            let entry = &snapshot.items()[item];
            (
                snapshot.documents()[entry.document].path.clone(),
                snapshot.item(item).line,
            )
        }
        Node::Unit(unit) => {
            let entry = snapshot.units()[unit];
            (
                snapshot.documents()[entry.document].path.clone(),
                snapshot.unit(unit).line,
            )
        }
    }
}

/// The `n`th test MID: a canonical uppercase ULID.
fn mid(n: u32) -> String {
    format!("01M7D8DZ2663WP3A03{n:08X}")
}

#[test]
fn no_read_panics_on_random_markdown() {
    const TOKENS: &[&str] = &[
        "word",
        "Wörter",
        "漢字",
        "a1",
        "needle",
        " ",
        " ",
        "\n",
        "\n",
        "\r\n",
        "\r",
        "\n\n",
        "*",
        "**",
        "_",
        "`",
        "``",
        "[",
        "]",
        "(",
        ")",
        "<",
        ">",
        "|",
        "\\",
        "&amp;",
        "&",
        ";",
        "&#x1F600;",
        "&eacute;",
        "# ",
        "### ",
        "- ",
        "> ",
        "1. ",
        "---",
        "***",
        "```",
        "~~~",
        "<!--",
        "-->",
        "\u{a0}",
        "\u{feff}",
        "\t",
        "    ",
        "\\|",
        "<span>",
        "</span>",
        "<a id=\"01M7D8DZ2663WP3A037SR2HJH2\"></a>",
        "<a id=\"01M7D8DZ2RBHGQBYAV7V3789H7\"></a>",
        "| Type | Requirement |",
        "| --- | --- |",
        "| ID | REQ-X |",
        "| Owner | a `b\\|c` d |",
        "[x](#01M7D8DZ2663WP3A037SR2HJH2)",
        "<https://x.test/p>",
        "![i](u.png)",
    ];
    // Documents of Unicode spaces only, then random ones.
    let spaces = [
        "\u{a0}",
        " \u{a0} ",
        "\u{3000}",
        "\u{2028}",
        "\u{feff}\u{a0}",
        "\t\u{a0}\n",
        "\u{85}",
    ];
    let mut state = 0x5EED;
    for round in 0..250 + spaces.len() {
        let text: String = match spaces.get(round) {
            Some(text) => (*text).to_owned(),
            None => {
                let length = (splitmix(&mut state) % 80) as usize;
                (0..length)
                    .map(|_| TOKENS[(splitmix(&mut state) % TOKENS.len() as u64) as usize])
                    .collect()
            }
        };
        let snapshot = snapshot(&[("docs/f.mara.md", text)]);
        let documents = documents(&snapshot);
        let walk = |query: &str| {
            let mut cursor = None;
            loop {
                let paging = Paging {
                    limit: 7,
                    cursor: cursor.as_ref(),
                };
                let page = search(&documents, query, &Filters::default(), &paging);
                match page.ok().and_then(|page| page.next_cursor) {
                    Some(next) => cursor = Some(next),
                    None => break,
                }
            }
        };
        walk("");
        for word in snapshot.documents()[0].file.document.words.iter().take(25) {
            walk(&word.text);
        }
        let mut nodes: Vec<String> = vec!["docs/f.mara.md".to_owned()];
        nodes.extend((0..snapshot.items().len()).map(|item| snapshot.item(item).mid.clone()));
        nodes.extend(
            (0..snapshot.units().len())
                .map(|unit| format!("docs/f.mara.md:{}", snapshot.unit(unit).line)),
        );
        for node in &nodes {
            let _ = get(&documents, node, None);
            let _ = relation_list(&documents, None, node, &[], &Paging::default());
        }
        let _ = item_list(&documents, &Filters::default(), &Paging::default());
    }
}

/// The run of letters and digits of `text` that starts at `at`; empty inside such a run.
fn spelled(text: &str, at: usize) -> &str {
    let (before, rest) = text.split_at(at);
    let end = rest.find(|c: char| !c.is_alphanumeric());
    match before.ends_with(char::is_alphanumeric) {
        true => "",
        false => &rest[..end.unwrap_or(rest.len())],
    }
}

#[test]
fn a_word_in_a_code_span_over_lines_has_the_span_s_start() {
    // The code span starts at its backtick, at byte 2.
    for input in ["> `\n> needle `", "- `\n  needle `", "> `a\n>  needle`"] {
        for nl in ["\n", "\r\n", "\r"] {
            let text = input.replace('\n', nl);
            let snapshot = snapshot(&[("docs/q.mara.md", text.clone())]);
            let postings = snapshot.postings("needle");
            assert_eq!(postings.len(), 1, "{text:?}");
            assert_eq!(postings[0].at, 2, "{text:?}");
            let documents = documents(&snapshot);
            let page = search(
                &documents,
                "needle",
                &Filters::default(),
                &Paging::default(),
            )
            .unwrap();
            assert_eq!(page.records[0].excerpt.line, 1, "{text:?}");
        }
    }
    // On one line, a word in a code span keeps its own position.
    let snapshot = snapshot(&[("docs/q.mara.md", "> `a  needle`".to_owned())]);
    assert_eq!(snapshot.postings("needle")[0].at, 6);
}
