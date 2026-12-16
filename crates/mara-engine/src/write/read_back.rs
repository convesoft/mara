//! The read-back of an edit ("Writing item text", ADR-READ-BACK-EVERY-EDIT): the parse of the new
//! contents against the parse the edit was computed from. Only the bytes that the splices replace
//! or insert may read differently. Every item, metadata row, top-level block and reference (link,
//! image, footnote reference) whose own bytes the edit leaves alone must read as before apart from
//! offsets, and nothing new may read as one outside the changed bytes. Link reference and footnote
//! definitions are document-wide, so this compares the whole document, with no exemption for an
//! item or narrative that a splice merely touches.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

use pulldown_cmark::{Event, Tag};

use super::{Expect, Misread, RowChange, Splice};
use crate::document::{Item, Reference, ReferenceKind, Row, front_matter};
use crate::fix::{ChangeKind, LinkChange};
use crate::snapshot::ParsedFile;

/// Checks that `new`, the parse of `old` with `splices` applied, reads as
/// [`super::ReadBack::edit`] requires.
pub(super) fn check(
    old: &ParsedFile,
    new: &ParsedFile,
    splices: &[Splice],
    links: Option<&[LinkChange]>,
) -> Result<(), Misread> {
    Reading::new(old, new, splices).check(links)
}

/// An edit's old and new parse, with where each splice's text lands.
struct Reading<'r> {
    old: &'r ParsedFile,
    new: &'r ParsedFile,
    splices: &'r [Splice],
    /// Where the text of each splice starts in the new contents.
    starts: Vec<usize>,
    /// Where the text of each splice ends in the new contents.
    ends: Vec<usize>,
    /// The shift of every offset after the first `n` splices, for each `n`.
    shifts: Vec<isize>,
    /// Where each line of the old contents starts.
    lines: Vec<usize>,
    /// The spans of the old items that the edit removes, in order.
    removed: Vec<Range<usize>>,
}

type Checked<T = ()> = Result<T, Misread>;

impl<'r> Reading<'r> {
    fn new(old: &'r ParsedFile, new: &'r ParsedFile, splices: &'r [Splice]) -> Reading<'r> {
        let mut shifts = vec![0isize];
        let mut starts = Vec::with_capacity(splices.len());
        let mut ends = Vec::with_capacity(splices.len());
        for splice in splices {
            let shift = shifts[shifts.len() - 1];
            let start = splice.range.start.saturating_add_signed(shift);
            starts.push(start);
            ends.push(start + splice.text.len());
            shifts.push(shift + splice.text.len() as isize - splice.range.len() as isize);
        }
        let bytes = &old.contents;
        let mut lines = vec![0];
        for (at, &byte) in bytes.iter().enumerate() {
            if byte == b'\n' || (byte == b'\r' && bytes.get(at + 1) != Some(&b'\n')) {
                lines.push(at + 1);
            }
        }
        Reading {
            old,
            new,
            splices,
            starts,
            ends,
            shifts,
            lines,
            removed: Vec::new(),
        }
    }

    fn check(mut self, links: Option<&[LinkChange]>) -> Checked {
        // Report the ending itself before the region checks report a missing item.
        super::check_html(&self.new.document, |at| self.inside_written(at))?;
        if markdown_start(&self.old.contents) != markdown_start(&self.new.contents) {
            return misread(
                1,
                "the edit would change how the front matter at the start of the document reads: \
                 end its closing `---` line with a line break"
                    .to_owned(),
            );
        }
        self.insertion_points()?;
        self.removals()?;
        let inserted = self.inserted()?;
        self.items(&inserted)?;
        self.rows()?;
        let mut checked = HashSet::new();
        if let Some(links) = links {
            self.repaired_references(links, &mut checked)?;
        }
        self.references(&mut checked)?;
        self.blocks()?;
        self.problems(&inserted)
    }

    /// The old line of the old `offset`.
    fn line(&self, offset: usize) -> usize {
        self.lines.partition_point(|&start| start <= offset)
    }

    /// The new offset of the old `offset`, which no splice replaces; text inserted at it comes
    /// before it.
    fn map(&self, offset: usize) -> usize {
        let before = self
            .splices
            .partition_point(|splice| splice.range.end <= offset);
        offset.saturating_add_signed(self.shifts[before])
    }

    /// The old offset of the new `offset`, which no splice writes; right after written text, it
    /// is the old offset right after what that text replaced.
    fn unmap(&self, offset: usize) -> usize {
        let before = self.ends.partition_point(|&end| end <= offset);
        offset.saturating_add_signed(-self.shifts[before])
    }

    /// The old line of the new `offset`: that of the splice whose text holds it, or of the old
    /// byte it was.
    fn old_line(&self, offset: usize) -> usize {
        if self.inside_written(offset) {
            let after = self.starts.partition_point(|&start| start <= offset);
            return self.line(self.splices[after - 1].range.start);
        }
        self.line(self.unmap(offset))
    }

    /// Whether a splice changes the old bytes `span`: replaces any of them or inserts strictly
    /// inside them.
    fn changed(&self, span: &Range<usize>) -> bool {
        let first = self
            .splices
            .partition_point(|splice| splice.range.end < span.start);
        self.splices[first..]
            .iter()
            .take_while(|splice| splice.range.start <= span.end)
            .any(|splice| crosses(&splice.range, span))
    }

    /// Whether a splice changes the old bytes `span` or replaces or inserts text right at either
    /// end of them.
    fn changed_at(&self, span: &Range<usize>) -> bool {
        let first = self
            .splices
            .partition_point(|splice| splice.range.end < span.start);
        self.splices
            .get(first)
            .is_some_and(|splice| splice.range.start <= span.end)
    }

    /// Whether the new byte `offset` is one that a splice writes.
    fn inside_written(&self, offset: usize) -> bool {
        let after = self.starts.partition_point(|&start| start <= offset);
        after > 0 && offset < self.ends[after - 1]
    }

    /// Whether the new bytes `span` hold text that a splice writes, or a place inside them where
    /// a splice deleted text.
    fn written(&self, span: &Range<usize>) -> bool {
        let first = self.ends.partition_point(|&end| end < span.start);
        (first..self.splices.len())
            .take_while(|&index| self.starts[index] <= span.end)
            .any(|index| crosses(&(self.starts[index]..self.ends[index]), span))
    }

    /// An inserted item goes between blocks: not inside an item, nor inside a block or link
    /// reference definition, which it would split.
    fn insertion_points(&self) -> Checked {
        let items = &self.old.document.items;
        let document = &self.old.document;
        let mut blocks: Vec<Range<usize>> = document.blocks.clone();
        blocks.extend(document.definitions.iter().cloned());
        blocks.sort_by_key(|block| block.start);
        let blocks = &blocks;
        let mut ends = Vec::with_capacity(blocks.len());
        for block in blocks {
            let previous = ends.last().copied().unwrap_or(0);
            ends.push(block.end.max(previous));
        }
        for splice in self.splices {
            let Expect::Item { .. } = splice.expect else {
                continue;
            };
            let at = splice.range.start;
            if let Some(item) = holder(items, at).filter(|item| item.span.start < at) {
                let message = format!("the edit would write an item into {}", named(item));
                return misread(self.line(at), message);
            }
            let before = blocks.partition_point(|block| block.start < at);
            if before > 0 && at < ends[before - 1] {
                let block = blocks[..before]
                    .iter()
                    .rfind(|block| at < block.end)
                    .expect("a block ends after the insertion point");
                let message = format!(
                    "the item written here would split the block that starts at line {}, such as \
                     a paragraph, list, table, quote or code block: write it before or after that \
                     block",
                    self.line(block.start)
                );
                return misread(self.line(at), message);
            }
        }
        Ok(())
    }

    /// Each removal takes exactly one item and, around it, only blank lines, spaces and
    /// separators.
    fn removals(&mut self) -> Checked {
        let items = &self.old.document.items;
        for splice in self.splices {
            if splice.expect != Expect::Removal {
                continue;
            }
            let range = &splice.range;
            let first = items.partition_point(|item| item.span.end <= range.start);
            let overlapping: Vec<&Item> = items[first..]
                .iter()
                .take_while(|item| item.span.start < range.end)
                .collect();
            let line = self.line(range.start);
            let [item] = overlapping[..] else {
                let count = overlapping.len();
                return misread(
                    line,
                    format!("the removal would take {count} items instead of one"),
                );
            };
            if item.span.start < range.start || range.end < item.span.end {
                return misread(line, format!("the removal would cut {}", named(item)));
            }
            let around = [range.start..item.span.start, item.span.end..range.end];
            if around
                .iter()
                .any(|part| !spacing(&self.old.contents[part.clone()]))
            {
                let message = "the removal would take narrative text with it".to_owned();
                return misread(line, message);
            }
            self.removed.push(item.span.clone());
        }
        Ok(())
    }

    /// Each inserted item reads as its own text: it starts where it was put, ends within its
    /// text, and each of its references that a definition decides uses one inside it. Bytes after
    /// its last block, such as definitions and trailing spaces, stay. Returns the index and lines
    /// of each.
    fn inserted(&self) -> Checked<Vec<(usize, usize, usize)>> {
        let items = &self.new.document.items;
        let references = &self.new.document.references;
        let mut inserted = Vec::new();
        for (index, splice) in self.splices.iter().enumerate() {
            let Expect::Item { at, len } = splice.expect else {
                continue;
            };
            let (start, end) = (self.starts[index] + at, self.starts[index] + at + len);
            let line = self.line(splice.range.start);
            let Some(found) = starting(items, start, |item| item.span.start) else {
                return misread(
                    line,
                    "the item written here would not be read where it is written: a block that \
                     starts before it, such as an unclosed code block, HTML block or comment, \
                     would take it in"
                        .to_owned(),
                );
            };
            let item = &items[found];
            inserted.push((found, item.line, item.end_line));
            if let Err(message) = super::check_item_end(item, end) {
                // A missing separator can end the region early. Name the offending heading
                // and table when the parser can explain the split.
                self.problems(&inserted)?;
                return misread(line, message.to_owned());
            }
            let first = references.partition_point(|reference| reference.span.start < start);
            let own = references[first..]
                .iter()
                .take_while(|reference| reference.span.start < end);
            for reference in own {
                let Some(definition) = &reference.definition else {
                    continue;
                };
                if start <= definition.start && definition.end <= end {
                    continue;
                }
                let message = format!(
                    "the item written here would not read as written: `{}` in it would use the \
                     definition `[{}]` at line {}, outside the item; give it a label that the \
                     item defines and that no earlier text does",
                    source(&self.new.contents, &reference.span),
                    label(&self.new.contents, definition),
                    self.old_line(definition.start)
                );
                return misread(line, message);
            }
        }
        Ok(inserted)
    }

    /// Each old item that the edit does not remove, and whose anchor it leaves alone, is read
    /// where its anchor moved: with its title unless the edit changes its heading, ending where
    /// its end moved unless the edit writes there, and with its rows as their changes make them.
    /// Every other new item is inserted or has an anchor that the edit writes.
    fn items(&self, inserted: &[(usize, usize, usize)]) -> Checked {
        let old_items = &self.old.document.items;
        let new_items = &self.new.document.items;
        let mut accounted = vec![false; new_items.len()];
        for &(index, _, _) in inserted {
            accounted[index] = true;
        }
        let mut removed = self.removed.iter().peekable();
        for item in old_items {
            if removed.next_if(|span| **span == item.span).is_some() {
                continue;
            }
            let named = named(item);
            if self.changed(&anchor(item)) {
                continue;
            }
            let at = self.map(item.span.start);
            let found = starting(new_items, at, |item| item.span.start)
                .filter(|&index| new_items[index].mid == item.mid);
            let Some(index) = found else {
                let message = format!(
                    "{named} would no longer read as an item: the edit changes text that it \
                     depends on"
                );
                return misread(item.line, message);
            };
            accounted[index] = true;
            let new_item = &new_items[index];
            if !self.changed(&(item.span.start..item.table.start)) && new_item.title != item.title {
                let message = format!(
                    "{named} would read differently: its title would read `{}`",
                    new_item.title
                );
                return misread(item.line, message);
            }
            let end = item.span.end;
            let limit = if item.body.is_empty() {
                super::padded_end(&self.old.contents, end)
            } else {
                end
            };
            if !self.changed_at(&(end..limit)) && new_item.span.end != self.map(end) {
                let message = format!(
                    "{named} would end elsewhere: text after it would join it, or text in it would \
                     leave it"
                );
                return misread(item.line, message);
            }
            let first = self
                .splices
                .partition_point(|splice| splice.range.end < item.span.start);
            let changes: Vec<_> = self.splices[first..]
                .iter()
                .take_while(|splice| splice.range.start <= limit)
                .flat_map(|splice| match &splice.expect {
                    Expect::Row(change) => std::slice::from_ref(change),
                    Expect::Rows(changes) => changes,
                    _ => &[],
                })
                .collect();
            if !changes.is_empty() && !self.expected_rows(item, new_item, &changes) {
                let message = format!(
                    "the metadata rows of {named} would not read back as the edit writes them"
                );
                return misread(item.line, message);
            }
        }
        for (item, _) in new_items.iter().zip(&accounted).filter(|(_, done)| !**done) {
            if !self.written(&anchor(item)) {
                let message = format!(
                    "the edit would make other text read as the item `{}` with MID {}",
                    item.title, item.mid
                );
                return misread(self.old_line(item.span.start), message);
            }
        }
        Ok(())
    }

    /// Check the sequence in source order. The splice that promotes a row also covers
    /// its bytes, so check the copied Markdown and its references here.
    fn expected_rows(&self, item: &Item, new: &Item, changes: &[&RowChange]) -> bool {
        // A new row can be inserted before the splice that removes the old tail.
        let mut edits = changes
            .iter()
            .copied()
            .filter(|change| !matches!(change, RowChange::Add { .. }))
            .peekable();
        let mut actual = new.rows.iter();
        for old in &item.rows {
            let at = old.span.start;
            if edits
                .next_if(|change| matches!(change, RowChange::Remove { at: start } if *start == at))
                .is_some()
            {
                continue;
            }
            let Some(row) = actual.next() else {
                return false;
            };
            if row.key != old.key {
                return false;
            }
            if let Some(RowChange::Set { at: start, value }) = edits.peek()
                && *start == at
            {
                if row.value != *value {
                    return false;
                }
                edits.next();
            } else if row.value != old.value
                || (self.changed(&old.span) && !self.copied_row(old, row))
            {
                return false;
            }
        }
        let added = changes.iter().filter_map(|change| match change {
            RowChange::Add { key, value } => Some((key, value)),
            _ => None,
        });
        edits.next().is_none() && actual.map(|row| (&row.key, &row.value)).eq(added)
    }

    fn copied_row(&self, old: &Row, new: &Row) -> bool {
        let references = |file: &'r ParsedFile, row: &Row| {
            let refs = &file.document.references;
            let first = refs.partition_point(|r| r.span.start < row.span.start);
            let end = refs.partition_point(|r| r.span.start < row.span.end);
            &refs[first..end]
        };
        let before = references(self.old, old);
        let after = references(self.new, new);
        let mut checked = HashSet::new();
        self.old.contents[old.span.clone()] == self.new.contents[new.span.clone()]
            && row_reading(old) == row_reading(new)
            && before.len() == after.len()
            && before
                .iter()
                .zip(after)
                .all(|(a, b)| self.same_reading(a, b, &mut checked))
    }

    /// Every metadata row whose bytes the edit leaves alone reads as before, in the same item,
    /// and no other row appears outside the text the edit writes.
    fn rows(&self) -> Checked {
        let old_rows = rows_of(&self.old.document.items);
        let new_rows = rows_of(&self.new.document.items);
        for &(item, row) in &old_rows {
            if self.changed(&row.span) {
                continue;
            }
            let at = self.map(row.span.start);
            let found =
                starting(&new_rows, at, |(_, row)| row.span.start).map(|index| new_rows[index]);
            if let Some((new_item, new_row)) = found
                && new_item.mid == item.mid
                && row_reading(new_row) == row_reading(row)
            {
                continue;
            }
            let link = |document: &'r ParsedFile, row: Option<&Row>| {
                let span = &row?.link.as_ref()?.span;
                let references = &document.document.references;
                starting(references, span.start, |reference| reference.span.start)
                    .map(|index| &references[index])
            };
            let after = found.map(|(_, row)| row);
            let (before, after_link) = (link(self.old, Some(row)), link(self.new, after));
            let what = match (found, before == after_link) {
                (Some((new_item, _)), _) if new_item.mid != item.mid => {
                    format!("would move to {}", named(new_item))
                }
                (Some((_, new_row)), _) if link_reading(new_row) == link_reading(row) => {
                    format!("would read `{}` instead of `{}`", new_row.value, row.value)
                }
                _ => change(before, after_link),
            };
            let message = format!(
                "{} would read differently: its `{}` row {what}{}",
                named(item),
                row.key,
                self.cause(before, after_link)
            );
            return misread(row.line, message);
        }
        for &(item, row) in &new_rows {
            if self.written(&row.span) {
                continue;
            }
            let at = self.unmap(row.span.start);
            if starting(&old_rows, at, |(_, row)| row.span.start).is_none() {
                let message = format!(
                    "the edit would make other text read as the `{}` row of {}",
                    row.key,
                    named(item)
                );
                return misread(self.old_line(row.span.start), message);
            }
        }
        Ok(())
    }

    // @mara implements ADR-READ-BACK-EVERY-EDIT
    /// Fix preserves reference order. Only a bare ID adds a link. A definition and all
    /// its users may share one splice with unrelated links, images and footnotes.
    fn repaired_references(&self, links: &[LinkChange], checked: &mut HashSet<usize>) -> Checked {
        self.repaired_footnotes(links, checked)?;
        let mut before = self.old.document.references.iter().peekable();
        let mut after = self.new.document.references.iter();
        let mut changes = links.iter().peekable();
        let mismatch = |at| Misread {
            line: self.line(at),
            message: "a repair would change a reference unexpectedly. Check the link, its title \
                      and any shared definition or write the link inline"
                .to_owned(),
        };
        while before.peek().is_some() || changes.peek().is_some() {
            let new = after.next();
            if let Some(change) = changes.next_if(|change| {
                before
                    .peek()
                    .is_none_or(|reference| change.at <= reference.span.start)
            }) {
                let title = match change.kind {
                    ChangeKind::BareId => "",
                    ChangeKind::Relation | ChangeKind::Mention => {
                        let old = before
                            .next()
                            .filter(|reference| {
                                reference.span.start == change.at
                                    && reference.kind == ReferenceKind::Link
                            })
                            .ok_or_else(|| mismatch(change.at))?;
                        if change.kind == ChangeKind::Relation {
                            ""
                        } else {
                            &old.title
                        }
                    }
                };
                if !new.is_some_and(|new| {
                    new.kind == ReferenceKind::Link
                        && new.destination == change.destination
                        && new.title == title
                        && self.repaired_owner(change.at, new.span.start)
                }) {
                    return Err(mismatch(change.at));
                }
            } else if let Some(old) = before.next()
                && !new.is_some_and(|new| {
                    self.repaired_owner(old.span.start, new.span.start)
                        && self.same_reading(old, new, checked)
                })
            {
                return Err(mismatch(old.span.start));
            }
        }
        if let Some(extra) = after.next() {
            return misread(
                self.old_line(extra.span.start),
                "the repair would add an unexpected reference".to_owned(),
            );
        }
        Ok(())
    }

    /// Adding an anchor promotes its own region from narrative to an item. Every
    /// other reference stays in its original item or in narrative.
    fn repaired_owner(&self, old: usize, new: usize) -> bool {
        let before = &self.old.document;
        let after = holder(&self.new.document.items, new);
        if let Some(item) = holder(&before.items, old) {
            return after.is_some_and(|owner| owner.mid == item.mid);
        }
        let regions = &before.anchorless;
        let prior = regions.partition_point(|region| region.span.end <= old);
        if regions
            .get(prior)
            .is_some_and(|region| region.span.contains(&old))
        {
            let index = prior + before.items.partition_point(|item| item.span.start < old);
            return self
                .new
                .document
                .items
                .get(index)
                .is_some_and(|item| item.span.contains(&new));
        }
        after.is_none()
    }

    /// Fix checks every link destination in source order against the plan, including
    /// links in notes. Compare the remaining Markdown once in the flat event stream,
    /// even for nested or cyclic notes. A splice can end partway through a note.
    fn repaired_footnotes(&self, links: &[LinkChange], checked: &mut HashSet<usize>) -> Checked {
        let old = &self.old.document.footnotes;
        let new = &self.new.document.footnotes;
        if old.events.is_empty() && new.events.is_empty() {
            return Ok(());
        }
        if old.events.len() != new.events.len()
            || !old.events.iter().zip(&new.events).all(same_note_event)
        {
            return misread(
                self.line(old.first.keys().copied().min().unwrap_or(0)),
                "a repair would change the Markdown of a footnote. Check its links and definitions"
                    .to_owned(),
            );
        }
        // Keep the same references in each note. Only bare IDs converted to links
        // before the definition shift its position in the reference sequence.
        let added: Vec<_> = links
            .iter()
            .filter(|link| link.kind == ChangeKind::BareId)
            .map(|link| link.at)
            .collect();
        let starts: HashMap<_, _> = new
            .first
            .iter()
            .map(|(&at, note)| (note.events.start, (at, note)))
            .collect();
        for (&at, note) in &old.first {
            let shift = added.partition_point(|&offset| offset < at);
            if let Some(&(written, other)) = starts.get(&note.events.start)
                && note.matches == other.matches
                && note.events == other.events
                && note.references.start + shift == other.references.start
                && note.references.end + shift == other.references.end
                && self.repaired_owner(at, written)
                && self.same_definition_start(at, written)
            {
                checked.insert(at);
            } else {
                return misread(
                    self.line(at),
                    "a repair would move or shadow this footnote definition".to_owned(),
                );
            }
        }
        Ok(())
    }

    /// An identical copy in another splice is a different target.
    fn same_definition_start(&self, old: usize, new: usize) -> bool {
        if !self.inside_written(new) {
            return self.unmap(new) == old;
        }
        let index = self.starts.partition_point(|&start| start <= new) - 1;
        self.splices[index].range.contains(&old)
    }

    /// Every link, image and footnote reference whose bytes the edit leaves alone reads as
    /// before, in the same item or narrative, and no other appears outside the text the edit
    /// writes.
    fn references(&self, checked: &mut HashSet<usize>) -> Checked {
        let old_references = &self.old.document.references;
        let new_references = &self.new.document.references;
        for reference in old_references {
            if self.changed(&reference.span) {
                continue;
            }
            let at = self.map(reference.span.start);
            let found = starting(new_references, at, |reference| reference.span.start)
                .map(|index| &new_references[index]);
            let old_owner = holder(&self.old.document.items, reference.span.start);
            let new_owner = holder(&self.new.document.items, at);
            let same_owner = old_owner.map(|item| &item.mid) == new_owner.map(|item| &item.mid);
            let same = found.is_some_and(|after| self.same_reading(reference, after, checked));
            if same && same_owner {
                continue;
            }
            let what = match same {
                true => match new_owner {
                    Some(item) => format!("would become part of {}", named(item)),
                    None => "would leave the item and become narrative".to_owned(),
                },
                false => change(Some(reference), found),
            };
            let message = format!(
                "{} would read differently: `{}` in it {what}{}",
                place(old_owner),
                source(&self.old.contents, &reference.span),
                self.cause(Some(reference), found)
            );
            return misread(self.line(reference.span.start), message);
        }
        for reference in new_references {
            if self.written(&reference.span) {
                continue;
            }
            let at = self.unmap(reference.span.start);
            if starting(old_references, at, |reference| reference.span.start).is_some() {
                continue;
            }
            let owner = holder(&self.new.document.items, reference.span.start);
            let message = format!(
                "{} would read differently: `{}` in it {}{}",
                place(owner),
                source(&self.new.contents, &reference.span),
                change(None, Some(reference)),
                self.cause(None, Some(reference))
            );
            return misread(self.old_line(reference.span.start), message);
        }
        Ok(())
    }

    /// Whether two references read alike: of one kind, leading to the same destination with the
    /// same title, and, for a footnote reference, to the same footnote definition.
    fn same_reading(
        &self,
        before: &Reference,
        after: &Reference,
        checked: &mut HashSet<usize>,
    ) -> bool {
        if before.kind != after.kind
            || before.destination != after.destination
            || before.title != after.title
        {
            return false;
        }
        if before.kind != ReferenceKind::Footnote {
            return true;
        }

        // Follow references between rewritten notes once, including cycles. An unchanged
        // definition start still permits a targeted edit such as renaming a link in the note.
        if let Some(old) = &before.definition
            && checked.contains(&old.start)
        {
            return true;
        }
        let mut pending = vec![(before, after)];
        while let Some((before, after)) = pending.pop() {
            let (Some(old), Some(new)) = (&before.definition, &after.definition) else {
                if before.definition != after.definition {
                    return false;
                }
                continue;
            };
            if !checked.insert(old.start) {
                continue;
            }
            if !self.inside_written(new.start) {
                if self.unmap(new.start) != old.start {
                    return false;
                }
                continue;
            }
            // A copy inserted elsewhere is a different target, even with identical Markdown.
            let index = self.starts.partition_point(|&start| start <= new.start) - 1;
            let splice = &self.splices[index];
            if !splice.range.contains(&old.start)
                || old.end > splice.range.end
                || new.end > self.ends[index]
            {
                return false;
            }
            let (left, right) = (&self.old.document, &self.new.document);
            let original = &left.footnotes.first[&old.start];
            let written = &right.footnotes.first[&new.start];
            if original.matches != written.matches
                || left.footnotes.events[original.events.clone()]
                    != right.footnotes.events[written.events.clone()]
            {
                return false;
            }
            pending.extend(
                left.references[original.references.clone()]
                    .iter()
                    .zip(&right.references[written.references.clone()])
                    .filter(|(reference, _)| reference.kind == ReferenceKind::Footnote),
            );
        }
        true
    }

    /// Every top-level block whose bytes the edit leaves alone still starts one where it moved, in the same item or narrative, and keeps its extent
    /// unless the edit writes right at one of its ends. No block starts where none did, away from
    /// the text the edit writes.
    fn blocks(&self) -> Checked {
        let old_blocks = &self.old.document.blocks;
        let new_blocks = &self.new.document.blocks;
        let owner = |document: &'r ParsedFile, at: usize| {
            holder(&document.document.items, at).map(|item| item.mid.as_str())
        };
        for block in old_blocks {
            if self.changed(block) {
                continue;
            }
            let start = self.map(block.start);
            let first = new_blocks.partition_point(|new| new.start < start);
            let mut starting_here = new_blocks[first..]
                .iter()
                .take_while(|new| new.start == start);
            let mut extent = block.clone();
            if holder(&self.old.document.items, block.start)
                .is_some_and(|item| item.table == *block)
            {
                extent.end = super::padded_end(&self.old.contents, block.end);
            }
            let kept = match self.changed_at(&extent) {
                true => starting_here.next().is_some(),
                false => {
                    let end = self.map(block.end);
                    starting_here.any(|new| new.end == end)
                }
            };
            if kept && owner(self.old, block.start) == owner(self.new, start) {
                continue;
            }
            let message = "the text here would read differently: the block it is in, such as a \
                           paragraph, list, table or code block, would join another, grow, shrink \
                           or move into another item or narrative"
                .to_owned();
            return misread(self.line(block.start), message);
        }
        // A new block that holds no written text starts where an old block started: one whose
        // extent the loop above compared, or the rest of one that the edit changed.
        for block in new_blocks {
            if self.written(block) {
                continue;
            }
            let at = self.unmap(block.start);
            if starting(old_blocks, at, |block| block.start).is_none() {
                let message = "the edit would make this text read as a block of its own, for \
                               example by splitting a block or a link reference definition"
                    .to_owned();
                return misread(self.old_line(block.start), message);
            }
        }
        Ok(())
    }

    /// No parse problem appears outside an inserted item.
    fn problems(&self, inserted: &[(usize, usize, usize)]) -> Checked {
        let removed: Vec<(usize, usize)> = self
            .removed
            .iter()
            .map(|span| (self.line(span.start), self.line(span.end.saturating_sub(1))))
            .collect();
        let inserted: Vec<(usize, usize)> = inserted
            .iter()
            .map(|&(_, first, last)| (first, last))
            .collect();
        let mut problems: HashMap<Cow<'static, str>, usize> = HashMap::new();
        for problem in self.old.document.diagnostics("") {
            if !within(problem.line, &removed) {
                *problems.entry(problem.code).or_default() += 1;
            }
        }
        let mut added = Vec::new();
        for problem in self.new.document.diagnostics("") {
            if within(problem.line, &inserted) {
                continue;
            }
            match problems.get_mut(&*problem.code) {
                Some(count) if *count > 0 => *count -= 1,
                _ => added.push(problem),
            }
        }
        // A missing separator is the cause of the other problems it brings, such as an empty
        // body of the item before it, so it is the one named.
        let named = match added.iter().position(|p| p.code == "missing-separator") {
            Some(index) => added.into_iter().nth(index),
            None => added.into_iter().next(),
        };
        let Some(problem) = named else {
            return Ok(());
        };
        let message = format!(
            "the edit would add a problem, `{}`: {}",
            problem.code, problem.message
        );
        let line = self
            .splices
            .first()
            .map_or(1, |splice| self.line(splice.range.start));
        misread(line, message)
    }

    /// Why a reference reads differently: the definition that decides it, when the edit removes,
    /// changes, adds or shadows one.
    fn cause(&self, before: Option<&Reference>, after: Option<&Reference>) -> String {
        let written = |reference: Option<&Reference>| {
            reference
                .and_then(|reference| reference.definition.clone())
                .filter(|definition| self.written(definition))
        };
        if let Some(definition) = before.and_then(|reference| reference.definition.clone()) {
            let original = label(&self.old.contents, &definition);
            let line = self.line(definition.start);
            let removed = self
                .removed
                .iter()
                .any(|span| span.start <= definition.start && definition.end <= span.end);
            if removed {
                return format!(
                    ", since the definition `[{original}]` it uses, at line {line}, is in the item \
                     being removed"
                );
            }
            if self.changed(&definition) {
                return format!(
                    ", since the edit changes the definition `[{original}]` at line {line} that it uses"
                );
            }
            if let Some(new) = written(after) {
                let added = label(&self.new.contents, &new);
                return format!(
                    ", since a definition `[{added}]` that the edit writes would come first and \
                     shadow the one at line {line} (`[{original}]`)"
                );
            }
            return String::new();
        }
        match written(after) {
            Some(definition) => format!(
                ", since a definition `[{}]` that the edit writes or changes would decide it",
                label(&self.new.contents, &definition)
            ),
            None => String::new(),
        }
    }
}

/// The repair plan checks destinations. Keep the link syntax, label and title
/// here, and compare every other event (including images and breaks) exactly.
fn same_note_event((before, after): (&Event<'_>, &Event<'_>)) -> bool {
    match (before, after) {
        (
            Event::Start(Tag::Link {
                link_type,
                title,
                id,
                ..
            }),
            Event::Start(Tag::Link {
                link_type: kind,
                title: text,
                id: label,
                ..
            }),
        ) => (link_type, title, id) == (kind, text, label),
        _ => before == after,
    }
}

fn misread<T>(line: usize, message: String) -> Checked<T> {
    Err(Misread { line, message })
}

/// Whether a splice of `range` changes the bytes `span`: replaces any of them, or inserts
/// strictly inside.
fn crosses(range: &Range<usize>, span: &Range<usize>) -> bool {
    (range.start < span.end && span.start < range.end)
        || (range.is_empty() && span.start < range.start && range.start < span.end)
}

/// Whether `bytes` hold only blank lines, spaces, tabs and thematic breaks.
fn spacing(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    text.split(['\n', '\r']).all(|line| {
        let marks: Vec<char> = line.chars().filter(|c| !matches!(c, ' ' | '\t')).collect();
        marks.is_empty()
            || (marks.len() >= 3
                && matches!(marks[0], '-' | '*' | '_')
                && marks.iter().all(|&c| c == marks[0]))
    })
}

/// The index of the element of `elements`, in source order, that starts at byte `at`.
fn starting<T>(elements: &[T], at: usize, start: impl Fn(&T) -> usize) -> Option<usize> {
    let index = elements.partition_point(|element| start(element) < at);
    (index < elements.len() && start(&elements[index]) == at).then_some(index)
}

/// The item of `items`, in source order, whose bytes hold byte `at`.
fn holder(items: &[Item], at: usize) -> Option<&Item> {
    let after = items.partition_point(|item| item.span.start <= at);
    items[..after].last().filter(|item| at < item.span.end)
}

/// The bytes of an item's anchor.
fn anchor(item: &Item) -> Range<usize> {
    item.span.start..item.span.start + format!("<a id=\"{}\"></a>", item.mid).len()
}

/// Every metadata row of `items`, with its item, in source order.
fn rows_of(items: &[Item]) -> Vec<(&Item, &Row)> {
    items
        .iter()
        .flat_map(|item| item.rows.iter().map(move |row| (item, row)))
        .collect()
}

/// Whether `line` lies in one of `spans`, in order and apart, of first and last lines.
fn within(line: usize, spans: &[(usize, usize)]) -> bool {
    let after = spans.partition_point(|&(first, _)| first <= line);
    spans[..after].last().is_some_and(|&(_, last)| line <= last)
}

fn named(item: &Item) -> String {
    format!("the item `{}` with MID {}", item.title, item.mid)
}

fn place(owner: Option<&Item>) -> String {
    match owner {
        Some(item) => named(item),
        None => "the narrative".to_owned(),
    }
}

fn source(contents: &[u8], span: &Range<usize>) -> String {
    String::from_utf8_lossy(&contents[span.clone()]).into_owned()
}

/// What a link reads as, apart from where it is: its text, path and fragment.
type LinkReading<'l> = Option<(&'l str, &'l str, Option<&'l str>)>;

/// What a row reads as, apart from where it is: its key, value, text and link.
type RowReading<'r> = (&'r str, &'r str, &'r str, LinkReading<'r>);

fn link_reading(row: &Row) -> LinkReading<'_> {
    let link = row.link.as_ref()?;
    Some((
        link.text.as_str(),
        link.path.as_str(),
        link.fragment.as_deref(),
    ))
}

fn row_reading(row: &Row) -> RowReading<'_> {
    (&row.key, &row.value, &row.text, link_reading(row))
}

/// How a reference changes.
fn change(before: Option<&Reference>, after: Option<&Reference>) -> String {
    let noun = |reference: &Reference| match reference.kind {
        ReferenceKind::Link => "a link",
        ReferenceKind::Image => "an image",
        ReferenceKind::Footnote => "a footnote reference",
    };
    match (before, after) {
        (Some(before), Some(after)) if before.kind == after.kind => match before.kind {
            ReferenceKind::Footnote => "would refer to another footnote".to_owned(),
            _ if before.destination == after.destination => {
                format!("would change its title to `{}`", after.title)
            }
            _ => format!(
                "would lead to `{}` instead of `{}`",
                after.destination, before.destination
            ),
        },
        (Some(before), Some(after)) => {
            format!("would become {} instead of {}", noun(after), noun(before))
        }
        (Some(before), None) => format!("would no longer be {}", noun(before)),
        (None, Some(after)) => format!("would become {} to `{}`", noun(after), after.destination),
        (None, None) => "would read differently".to_owned(),
    }
}

/// The label of the definition at `definition`.
fn label(contents: &[u8], definition: &Range<usize>) -> String {
    let text = String::from_utf8_lossy(&contents[definition.clone()]);
    let label = text
        .strip_prefix('[')
        .and_then(|rest| rest.split_once("]:"))
        .map_or(text.as_ref(), |(label, _)| label);
    label.to_owned()
}

/// The bytes before the first Markdown line, a byte order mark and front matter, without the
/// line ending of the front matter's closing line, which an edit may add.
fn markdown_start(contents: &[u8]) -> &[u8] {
    let start = match std::str::from_utf8(contents) {
        Ok(text) => front_matter(text).0,
        Err(_) => 0,
    };
    contents[..start].trim_ascii_end()
}
