//! Locate the bytes of a parsed Markdown link that an edit may replace.

use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Fix,
    Relink,
}

// @mara implements ADR-LINK-DESTINATION-SPELLING
/// Fix needs a unique literal destination.
pub(crate) fn inline_destination(
    source: &str,
    close: usize,
    destination: &str,
) -> Option<Range<usize>> {
    let body = source.strip_suffix(')')?;
    // After a line break the parser omits indentation and quote markers from
    // the label's children. Never scan past other text for a lookalike bracket.
    let tail = body.get(close..)?.trim_start_matches([' ', '\t', '>']);
    let rest = skip_space(tail.strip_prefix("](")?);
    literal_destination(body, rest, destination)
}

fn literal_destination(source: &str, rest: &str, destination: &str) -> Option<Range<usize>> {
    let written = rest.strip_prefix('<').unwrap_or(rest);
    let mut after = written.strip_prefix(destination)?;
    if rest.starts_with('<') {
        after = after.strip_prefix('>')?;
    }
    if !after.is_empty() && !after.starts_with([' ', '\t', '\n', '\r']) {
        return None;
    }
    // Leading whitespace belongs to the URL only inside angle brackets.
    let unique = if destination.starts_with([' ', '\t', '<']) {
        source.matches(&format!("<{destination}>")).count() == 1
    } else {
        source.matches(destination).count() == 1
    };
    let start = source.len() - written.len();
    unique.then_some(start..start + destination.len())
}

/// Skip horizontal space and at most one line ending before a literal destination.
fn skip_space(text: &str) -> &str {
    let text = text.trim_start_matches([' ', '\t']);
    text.strip_prefix("\r\n")
        .or_else(|| text.strip_prefix(['\n', '\r']))
        .unwrap_or(text)
        .trim_start_matches([' ', '\t'])
}

/// The definition may include indentation in a raw Markdown slice. A move uses the parser's
/// span, starting at the opening bracket, and the same label rules as a rename.
fn definition_start(source: &str, operation: Operation) -> Option<&str> {
    let open = match operation {
        Operation::Fix => source.find('[')?,
        Operation::Relink => 0,
    };
    let close = open + label_end(&source.as_bytes()[open..], operation)?;
    let rest = source[close + 1..].strip_prefix(':')?;
    let rest = match operation {
        Operation::Relink => rest.trim_start(),
        Operation::Fix => skip_space(rest),
    };
    Some(rest)
}

pub(crate) fn definition_destination(source: &str, destination: &str) -> Option<Range<usize>> {
    let rest = definition_start(source, Operation::Fix)?;
    literal_destination(source, rest, destination)
}

// @mara implements ADR-LINK-DESTINATION-SPELLING
/// Start at the end of the label. Neither a copy of the destination in the label nor one
/// in the title identifies the bytes to change.
pub(crate) fn inline_path(
    contents: &str,
    span: &Range<usize>,
    destination: &str,
) -> Option<Range<usize>> {
    let source = &contents[span.clone()];
    let label = source.strip_prefix('!').unwrap_or(source);
    let close = label_end(label.as_bytes(), Operation::Relink)?;
    let rest = skip_space(label[close + 1..].strip_prefix('(')?);
    let (path, after) = spelled_path(rest, span.end, destination)?;
    let tail = after
        .strip_suffix(')')?
        .trim_matches([' ', '\t', '\n', '\r']);
    if !tail.is_empty() {
        let quote = match tail.as_bytes()[0] {
            b'(' => ')',
            b @ (b'\'' | b'"') => char::from(b),
            _ => return None,
        };
        let mut title = tail[1..].chars();
        loop {
            match title.next()? {
                '\\' => {
                    title.next()?;
                }
                c if c == quote => break,
                _ => {}
            }
        }
        if !title.as_str().is_empty() {
            return None;
        }
    }
    Some(path)
}

pub(crate) fn definition_path(
    contents: &str,
    span: &Range<usize>,
    destination: &str,
) -> Option<Range<usize>> {
    let rest = definition_start(&contents[span.clone()], Operation::Relink)?;
    let (path, after) = spelled_path(rest, span.end, destination)?;
    (after.is_empty() || after.starts_with([' ', '\t', '\n', '\r'])).then_some(path)
}

/// Match the parsed destination, allowing Markdown escapes. Keep the query and fragment
/// exactly as written, including any escape on their delimiter.
fn spelled_path<'a>(
    rest: &'a str,
    end: usize,
    destination: &str,
) -> Option<(Range<usize>, &'a str)> {
    let pointy = rest.starts_with('<');
    let mut written = rest.strip_prefix('<').unwrap_or(rest);
    let start = end - written.len();
    let mut path_end = None;
    for c in destination.chars() {
        if matches!(c, '?' | '#') {
            path_end.get_or_insert(end - written.len());
        }
        if c.is_ascii_punctuation() && written.starts_with('\\') && written[1..].starts_with(c) {
            written = &written[1..];
        }
        written = written.strip_prefix(c)?;
    }
    let path = start..path_end.unwrap_or(end - written.len());
    if pointy {
        written = written.strip_prefix('>')?;
    }
    Some((path, written))
}

/// Fix expects a reference label with no unescaped brackets. Relink also skips nested
/// brackets and code spans when locating the end of link text.
fn label_end(bytes: &[u8], operation: Operation) -> Option<usize> {
    if bytes.first() != Some(&b'[') {
        return None;
    }
    let mut depth = 0usize;
    let mut at = 1;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => {
                at += 2;
                continue;
            }
            b'`' if operation == Operation::Relink => {
                let run_at = |start: usize| {
                    let rest = bytes[start..].iter();
                    rest.take_while(|&&byte| byte == b'`').count()
                };
                let run = run_at(at);
                at += run;
                // A code span ends at the next run of as many backticks; without one, the
                // backticks are text.
                let mut scan = at;
                while scan < bytes.len() {
                    if bytes[scan] == b'`' {
                        let next = run_at(scan);
                        if next == run {
                            at = scan + next;
                            break;
                        }
                        scan += next;
                    } else {
                        scan += 1;
                    }
                }
                continue;
            }
            b'[' if operation == Operation::Fix => return None,
            b'[' => depth += 1,
            b']' => match depth.checked_sub(1) {
                Some(outer) => depth = outer,
                None => return Some(at),
            },
            _ => {}
        }
        at += 1;
    }
    None
}

/// The replacement that gives the link at `span` of `contents`, whose text reads `old`, the text
/// `new`: the bytes to replace and their new text. Within the brackets, a single `old` written
/// as it reads is replaced, so emphasis around it stays; otherwise the whole text is. A
/// collapsed `[label][]` or shortcut `[label]` reference, whose text is also its label, becomes
/// the full reference `[new][label]`, which uses the same definition. `None` for a link that does
/// not start with its bracketed text, such as an autolink.
pub(super) fn relabel(
    contents: &str,
    span: &Range<usize>,
    old: &str,
    new: &str,
) -> Option<(Range<usize>, String)> {
    let source = &contents[span.clone()];
    let close = label_end(source.as_bytes(), Operation::Relink)?;
    let label = &source[1..close];
    let rest = &source[close + 1..];
    if rest.starts_with('(') || (rest.starts_with('[') && !rest.starts_with("[]")) {
        let mut found = label.match_indices(old);
        let within = match (found.next(), found.next()) {
            (Some((at, _)), None) if !old.is_empty() => 1 + at..1 + at + old.len(),
            _ => 1..close,
        };
        return Some((
            span.start + within.start..span.start + within.end,
            new.to_owned(),
        ));
    }
    Some((span.clone(), format!("[{new}][{label}]")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: &str = "01M7D8DZ2663WP3A037SR2HJH2";

    /// `See <link>.` with `new.md` in place of the path that `link`, which reads as `path`, writes.
    fn inline(link: &str, path: &str) -> Option<String> {
        let mut text = format!("See {link}.");
        let span = 4..4 + link.len();
        let range = inline_path(&text, &span, &format!("{path}#{M}"))?;
        text.replace_range(range, "new.md");
        Some(text)
    }

    #[test]
    fn finds_the_path_that_an_inline_link_writes() {
        for (link, path, moved) in [
            (format!("[a](#{M})"), "", format!("[a](new.md#{M})")),
            (
                format!("[a](b.mara.md#{M})"),
                "b.mara.md",
                format!("[a](new.md#{M})"),
            ),
            (
                format!("[a](../x/b.mara.md#{M} \"t\")"),
                "../x/b.mara.md",
                format!("[a](new.md#{M} \"t\")"),
            ),
            (
                format!("[a](  b.mara.md#{M}\n)"),
                "b.mara.md",
                format!("[a](  new.md#{M}\n)"),
            ),
            (
                format!("[a](<my b.mara.md#{M}>)"),
                "my b.mara.md",
                format!("[a](<new.md#{M}>)"),
            ),
            (
                format!("[a](d(1)/b.mara.md#{M})"),
                "d(1)/b.mara.md",
                format!("[a](new.md#{M})"),
            ),
            (
                format!("[a](d\\(/b.mara.md#{M})"),
                "d(/b.mara.md",
                format!("[a](new.md#{M})"),
            ),
            (
                format!("[x\\](y)](b.mara.md#{M})"),
                "b.mara.md",
                format!("[x\\](y)](new.md#{M})"),
            ),
            (
                format!("[a](b.mara.md#{M} \"see #{M})\")"),
                "b.mara.md",
                format!("[a](new.md#{M} \"see #{M})\")"),
            ),
        ] {
            assert_eq!(inline(&link, path), Some(format!("See {moved}.")), "{link}");
        }
        // A reference link writes no destination, and what is found must read as the path.
        assert_eq!(inline("[a][r]", ""), None);
        assert_eq!(inline(&format!("[a](b&amp;c#{M})"), "b&c"), None);
    }

    #[test]
    fn finds_the_path_that_a_definition_writes() {
        for (definition, path, moved) in [
            (format!("[r]: #{M}"), "", format!("[r]: new.md#{M}")),
            (
                format!("[r]:b.mara.md#{M}"),
                "b.mara.md",
                format!("[r]:new.md#{M}"),
            ),
            (
                format!("[r\\]x]:\n  b.mara.md#{M} \"t\""),
                "b.mara.md",
                format!("[r\\]x]:\n  new.md#{M} \"t\""),
            ),
            (
                format!("[r]: <a b.mara.md#{M}> 't'"),
                "a b.mara.md",
                format!("[r]: <new.md#{M}> 't'"),
            ),
        ] {
            let span = 0..definition.len();
            let range = definition_path(&definition, &span, &format!("{path}#{M}")).unwrap();
            let mut text = definition.clone();
            text.replace_range(range, "new.md");
            assert_eq!(text, moved, "{definition}");
        }
        let definition = format!("[r]: other#{M}");
        assert_eq!(
            definition_path(&definition, &(0..definition.len()), &format!("b#{M}")),
            None
        );
    }

    // @mara verifies ADR-LINK-DESTINATION-SPELLING
    #[test]
    fn only_a_move_matches_escaped_punctuation() {
        let destination = format!("a.md#{M}");
        let link = format!("[x](a\\.md#{M})");
        assert_eq!(inline_destination(&link, 2, &destination), None);
        assert_eq!(inline(&link, "a.md"), Some(format!("See [x](new.md#{M}).")));

        let definition = format!("[r]: a\\.md#{M}");
        assert_eq!(definition_destination(&definition, &destination), None);
        assert_eq!(
            definition_path(&definition, &(0..definition.len()), &destination),
            Some(5..10)
        );
    }

    #[test]
    fn opening_space_in_a_title_is_not_part_of_a_bare_path() {
        let link = format!("[x](< a#{M}> \" ]( a#{M} )\")");
        let destination = format!(" a#{M}");
        let range = inline_destination(&link, 2, &destination).unwrap();
        assert_eq!(range, 5..5 + destination.len());
    }

    #[test]
    fn a_definition_can_be_literal_but_unlocatable_for_a_move() {
        for (source, path) in [
            (format!("[r]:\u{a0}a#{M}"), "\u{a0}a"),
            (format!("[r`]: a#{M} '`'"), "a"),
        ] {
            let destination = format!("{path}#{M}");
            let range = definition_destination(&source, &destination).unwrap();
            assert_eq!(&source[range], destination);
            assert_eq!(
                definition_path(&source, &(0..source.len()), &destination),
                None
            );
        }
    }

    #[test]
    fn relabels_each_form_of_link() {
        for (link, new) in [
            (format!("[REQ-OLD](#{M})"), format!("[REQ-NEW](#{M})")),
            (
                format!("[**REQ-OLD**](#{M})"),
                format!("[**REQ-NEW**](#{M})"),
            ),
            (format!("[REQ\\-OLD](#{M})"), format!("[REQ-NEW](#{M})")),
            ("[REQ-OLD][r]".to_owned(), "[REQ-NEW][r]".to_owned()),
            ("[REQ-OLD][]".to_owned(), "[REQ-NEW][REQ-OLD]".to_owned()),
            ("[REQ-OLD]".to_owned(), "[REQ-NEW][REQ-OLD]".to_owned()),
            (
                format!("[`a]`REQ-OLD](#{M})"),
                format!("[`a]`REQ-NEW](#{M})"),
            ),
        ] {
            let span = 0..link.len();
            let (range, text) = relabel(&link, &span, "REQ-OLD", "REQ-NEW").unwrap();
            let mut out = link.clone();
            out.replace_range(range, &text);
            assert_eq!(out, new, "{link}");
        }
        assert_eq!(relabel("<https://x>", &(0..11), "a", "b"), None);
    }
}
