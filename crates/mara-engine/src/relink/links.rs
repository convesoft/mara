//! Locate the bytes of a parsed Markdown link that an edit may replace.

use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Fix,
    Relink,
}

// @mara implements ADR-LINK-DESTINATION-SPELLING
/// Fix needs a unique literal destination. A move accepts escaped punctuation and uses the
/// last matching path, even when a title repeats it (mara-j30pfj).
fn inline(source: &str, path: &str, fragment: &str, operation: Operation) -> Option<Range<usize>> {
    if operation == Operation::Fix && !source.ends_with(')') {
        return None;
    }
    let needle = format!("#{fragment}");
    let mut found = None;
    for (at, _) in source.rmatch_indices(&needle) {
        let end = at + needle.len();
        let pointy = match source.as_bytes().get(end) {
            Some(b'>') => true,
            Some(b')' | b' ' | b'\t' | b'\n' | b'\r') => false,
            _ => continue,
        };
        let before = &source[..at];
        let start = match operation {
            Operation::Relink => destination_start(before.as_bytes(), pointy),
            Operation::Fix => literal_start(before, path, pointy),
        };
        let Some(start) = start else { continue };
        if operation == Operation::Relink {
            if unescape(&before[start..]) == path {
                return Some(start..end);
            }
            continue;
        }
        let after = &source[end + usize::from(pointy)..];
        if after == ")" || after.starts_with([' ', '\t', '\n', '\r']) {
            if found.is_some() {
                return None;
            }
            found = Some(start..end);
        }
    }
    found
}

/// A bare destination starts after the opening whitespace. Only angle brackets can
/// enclose a path whose first byte is itself whitespace or `<`.
fn literal_start(before: &str, path: &str, pointy: bool) -> Option<usize> {
    let prefix = before.strip_suffix(path)?;
    let space = if pointy {
        prefix.strip_suffix('<')?
    } else {
        prefix
    };
    let opener = space.trim_end_matches([' ', '\t', '\n', '\r']);
    if !opener.ends_with("](") {
        return None;
    }
    let rest = skip_space(&before[opener.len()..]);
    (rest.starts_with('<') == pointy && rest.len() == path.len() + usize::from(pointy))
        .then_some(prefix.len())
}

/// Skip horizontal space and at most one line ending before a literal destination.
fn skip_space(text: &str) -> &str {
    let text = text.trim_start_matches([' ', '\t']);
    text.strip_prefix("\r\n")
        .or_else(|| text.strip_prefix(['\n', '\r']))
        .unwrap_or(text)
        .trim_start_matches([' ', '\t'])
}

pub(crate) fn inline_destination(source: &str, destination: &str) -> Option<Range<usize>> {
    let (path, fragment) = destination.split_once('#')?;
    inline(source, path, fragment, Operation::Fix)
}

pub(super) fn inline_path(
    contents: &str,
    span: &Range<usize>,
    path: &str,
    fragment: &str,
) -> Option<Range<usize>> {
    let range = inline(&contents[span.clone()], path, fragment, Operation::Relink)?;
    Some(span.start + range.start..span.start + range.end - fragment.len() - 1)
}

/// Where a destination ending at the end of `before` starts: after the `<` of a pointy one, and
/// otherwise after the space, line break or unbalanced `(` before it.
fn destination_start(before: &[u8], pointy: bool) -> Option<usize> {
    let mut depth = 0usize;
    let mut at = before.len();
    while at > 0 {
        let byte = before[at - 1];
        let escaped = escaped(before, at - 1);
        match byte {
            b'<' if pointy && !escaped => return Some(at),
            b'\n' | b'\r' if pointy => return None,
            b' ' | b'\t' | b'\n' | b'\r' if !pointy => return Some(at),
            b'(' if !pointy && !escaped => match depth.checked_sub(1) {
                Some(outer) => depth = outer,
                None => return Some(at),
            },
            b')' if !pointy && !escaped => depth += 1,
            _ => {}
        }
        at -= 1;
    }
    None
}

/// Whether the byte at `at` follows an odd number of backslashes.
fn escaped(bytes: &[u8], at: usize) -> bool {
    bytes[..at]
        .iter()
        .rev()
        .take_while(|&&byte| byte == b'\\')
        .count()
        % 2
        == 1
}

/// The definition may include indentation in a raw Markdown slice. A move uses the parser's
/// span, starting at the opening bracket, and the same label rules as a rename.
fn definition(
    source: &str,
    path: &str,
    fragment: &str,
    operation: Operation,
) -> Option<Range<usize>> {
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
    let (destination, after) = if let Some(inner) = rest.strip_prefix('<') {
        inner.split_once('>')?
    } else {
        rest.split_at(
            rest.find(|c: char| c.is_ascii_whitespace())
                .unwrap_or(rest.len()),
        )
    };
    let written = destination.strip_suffix(fragment)?.strip_suffix('#')?;
    let matches = match operation {
        Operation::Fix => {
            written == path && (after.is_empty() || after.starts_with([' ', '\t', '\n', '\r']))
        }
        Operation::Relink => unescape(written) == path,
    };
    let start = source.len() - rest.len() + usize::from(rest.starts_with('<'));
    matches.then_some(start..start + destination.len())
}

pub(crate) fn definition_destination(source: &str, destination: &str) -> Option<Range<usize>> {
    let (path, fragment) = destination.split_once('#')?;
    definition(source, path, fragment, Operation::Fix)
}

pub(super) fn definition_path(
    contents: &str,
    span: &Range<usize>,
    path: &str,
    fragment: &str,
) -> Option<Range<usize>> {
    let range = definition(&contents[span.clone()], path, fragment, Operation::Relink)?;
    Some(span.start + range.start..span.start + range.end - fragment.len() - 1)
}

/// `text` with each backslash escape of ASCII punctuation read as the character, as CommonMark
/// reads a link destination.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.peek() {
            Some(&next) if c == '\\' && next.is_ascii_punctuation() => {
                out.push(next);
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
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
                let run = bytes[at..].iter().take_while(|&&byte| byte == b'`').count();
                at += run;
                // A code span ends at the next run of as many backticks; without one, the
                // backticks are text.
                let mut scan = at;
                while scan < bytes.len() {
                    if bytes[scan] == b'`' {
                        let next = bytes[scan..]
                            .iter()
                            .take_while(|&&byte| byte == b'`')
                            .count();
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

    fn inline(link: &str, path: &str) -> Option<String> {
        let text = format!("See {link}.");
        let span = 4..4 + link.len();
        inline_path(&text, &span, path, M).map(|range| text[range].to_owned())
    }

    #[test]
    fn finds_the_path_that_an_inline_link_writes() {
        for (link, path, written) in [
            (format!("[a](#{M})"), "", ""),
            (format!("[a](b.mara.md#{M})"), "b.mara.md", "b.mara.md"),
            (
                format!("[a](../x/b.mara.md#{M} \"t\")"),
                "../x/b.mara.md",
                "../x/b.mara.md",
            ),
            (format!("[a](  b.mara.md#{M}\n)"), "b.mara.md", "b.mara.md"),
            (
                format!("[a](<my b.mara.md#{M}>)"),
                "my b.mara.md",
                "my b.mara.md",
            ),
            (
                format!("[a](d(1)/b.mara.md#{M})"),
                "d(1)/b.mara.md",
                "d(1)/b.mara.md",
            ),
            (
                format!("[a](d\\(/b.mara.md#{M})"),
                "d(/b.mara.md",
                "d\\(/b.mara.md",
            ),
            (
                format!("[x\\](y)](b.mara.md#{M})"),
                "b.mara.md",
                "b.mara.md",
            ),
            (
                format!("[a](b.mara.md#{M} \"see #{M})\")"),
                "b.mara.md",
                "b.mara.md",
            ),
        ] {
            assert_eq!(inline(&link, path).as_deref(), Some(written), "{link}");
        }
        // A reference link writes no destination, and what is found must read as the path.
        assert_eq!(inline("[a][r]", ""), None);
        assert_eq!(inline(&format!("[a](b&amp;c#{M})"), "b&c"), None);
    }

    #[test]
    fn finds_the_path_that_a_definition_writes() {
        for (definition, path, written) in [
            (format!("[r]: #{M}"), "", ""),
            (format!("[r]:b.mara.md#{M}"), "b.mara.md", "b.mara.md"),
            (
                format!("[r\\]x]:\n  b.mara.md#{M} \"t\""),
                "b.mara.md",
                "b.mara.md",
            ),
            (
                format!("[r]: <a b.mara.md#{M}> 't'"),
                "a b.mara.md",
                "a b.mara.md",
            ),
        ] {
            let span = 0..definition.len();
            let found = definition_path(&definition, &span, path, M);
            assert_eq!(
                found.map(|range| &definition[range]),
                Some(written),
                "{definition}"
            );
        }
        let definition = format!("[r]: other#{M}");
        assert_eq!(
            definition_path(&definition, &(0..definition.len()), "b", M),
            None
        );
    }

    // @mara verifies ADR-LINK-DESTINATION-SPELLING
    #[test]
    fn only_a_move_matches_escaped_punctuation() {
        let destination = format!("a.md#{M}");
        let link = format!("[x](a\\.md#{M})");
        assert_eq!(inline_destination(&link, &destination), None);
        assert_eq!(inline(&link, "a.md").as_deref(), Some("a\\.md"));

        let definition = format!("[r]: a\\.md#{M}");
        assert_eq!(definition_destination(&definition, &destination), None);
        assert_eq!(
            definition_path(&definition, &(0..definition.len()), "a.md", M),
            Some(5..10)
        );
    }

    #[test]
    fn opening_space_in_a_title_is_not_part_of_a_bare_path() {
        let link = format!("[x](< a#{M}> \" ]( a#{M} )\")");
        let destination = format!(" a#{M}");
        let range = inline_destination(&link, &destination).unwrap();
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
            assert_eq!(definition_path(&source, &(0..source.len()), path, M), None);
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
