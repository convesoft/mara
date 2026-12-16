//! MID anchors and block endings that the Markdown parser misses in raw HTML.

use super::anchor_line;

pub(super) const END_TAG_CASE: &str = "html-end-tag-case";
pub(super) const END_TAG_MISMATCH: &str = "html-end-tag-mismatch";

/// The tag names of the blocks that end at a line holding their end tag, with that end tag.
const RAW: [(&str, &str); 4] = [
    ("script", "</script>"),
    ("pre", "</pre>"),
    ("style", "</style>"),
    ("textarea", "</textarea>"),
];

/// One HTML block, read line by line.
#[derive(Default)]
pub(super) struct HtmlBlock {
    started: bool,
    /// The lowercase end tag of a `script`, `pre`, `style` or `textarea` block, until a line
    /// holds it.
    end_tag: Option<&'static str>,
    /// GitHub ends the block here, but `pulldown-cmark` reads on as HTML.
    swallowed: bool,
}

/// What one line of an HTML block holds.
pub(super) enum HtmlLine<'l> {
    Other,
    /// The line is a MID anchor; its MID.
    Anchor(&'l str),
    MissedEnd(&'static str, String),
}

impl HtmlBlock {
    // @mara implements REQ-SOURCE-IS-PUBLISHED-FORM
    // @mara implements REQ-REPORT-EVERY-PROBLEM
    pub(super) fn line<'l>(&mut self, line: &'l str) -> HtmlLine<'l> {
        if !self.started {
            self.started = true;
            self.end_tag = raw_end_tag(line);
        }
        if self.swallowed {
            return HtmlLine::Other;
        }
        if let Some(end) = self.end_tag {
            // Both readers end at the end of the line, regardless of earlier tags on it.
            if line.contains(end) {
                self.end_tag = None;
            } else if let Some(found) = closing_tag(line) {
                self.swallowed = true;
                if found.eq_ignore_ascii_case(end) {
                    return HtmlLine::MissedEnd(
                        END_TAG_CASE,
                        format!(
                            "write this end tag in lowercase, `{end}`: Mara's Markdown parser ends \
                             the HTML block only there, so it reads what follows as HTML, unlike \
                             GitHub"
                        ),
                    );
                }
                return HtmlLine::MissedEnd(
                    END_TAG_MISMATCH,
                    format!(
                        "GitHub ends this HTML block at `{found}`, but Mara reads on until `{end}`. \
                         Close the block with `{end}` on this line or put the example in a fenced \
                         code block"
                    ),
                );
            }
        }
        anchor_line(line).map_or(HtmlLine::Other, HtmlLine::Anchor)
    }
}

/// The lowercase end tag of a block whose first line opens `script`, `pre`, `style` or
/// `textarea`, as CommonMark recognizes those blocks.
fn raw_end_tag(line: &str) -> Option<&'static str> {
    let rest = line.trim_start_matches(' ').strip_prefix('<')?;
    RAW.iter().find_map(|&(name, end)| {
        let opens = rest
            .as_bytes()
            .get(..name.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(name.as_bytes()));
        let after = rest.as_bytes().get(name.len()).copied();
        (opens && after.is_none_or(|byte| byte.is_ascii_whitespace() || byte == b'>'))
            .then_some(end)
    })
}

fn closing_tag(line: &str) -> Option<&str> {
    line.match_indices("</").find_map(|(at, _)| {
        RAW.iter().find_map(|&(_, end)| {
            line[at..]
                .get(..end.len())
                .filter(|tag| tag.eq_ignore_ascii_case(end))
        })
    })
}
