//! `item update` (REQ-UPDATE-ITEM).

use std::collections::HashMap;

use super::{
    EditError, Written, WrittenFile, body, body_text, document_text, field_values, heading, kind,
    own_item, problems_of, read_back, resolve_item, schema, summary, unknown_field,
};
use crate::document::{Item, label_name};
use crate::schema::{Schema, TypeDecl};
use crate::snapshot::Snapshot;
use crate::work::WorkCounts;
use crate::write::{self, Expect, ReadBack, Splice};

/// A request to update an item: each part given replaces that part.
#[derive(Clone, Copy, Debug)]
pub struct Update<'r> {
    /// The item: an ID, a MID or `<path>:<line>`.
    pub item: &'r str,
    pub title: Option<&'r str>,
    /// `<key>=<value>` pairs, `Status` among them. The values of a key replace all its rows.
    pub fields: &'r [(String, String)],
    /// Names of optional fields whose rows all go.
    pub clear: &'r [String],
    pub body: Option<&'r str>,
}

// @mara implements REQ-UPDATE-ITEM
// @mara implements REQ-STABLE-IDENTITY
/// Replaces the title, the rows of each field given and the body of an item, and removes the rows
/// of each field cleared, and nothing else (REQ-UPDATE-ITEM): its anchor, its `Type` and `ID`
/// rows, its relations and every other row stay as they are.
pub fn update(
    snapshot: &Snapshot,
    request: &Update<'_>,
    work: &mut WorkCounts,
) -> Result<Written, EditError> {
    if request.title.is_none()
        && request.fields.is_empty()
        && request.clear.is_empty()
        && request.body.is_none()
    {
        return Err(EditError::new(
            "invalid-argument",
            "an update names a new title, field values, fields to clear or body".to_owned(),
        ));
    }
    let schema = schema(snapshot)?;
    let index = resolve_item(snapshot, request.item)?;
    let document = &snapshot.documents()[snapshot.items()[index].document];
    let (path, file) = (document.path.as_str(), &*document.file);
    let item = snapshot.item(index);
    let text = document_text(snapshot, snapshot.items()[index].document)?;
    let mut splices: Vec<Splice> = Vec::new();
    let mut table_end = write::padded_end(text.as_bytes(), item.table.end);

    if let Some(title) = request.title {
        let heading = heading(file, item).ok_or_else(|| {
            EditError::invalid(format!("{path}: the heading of the item cannot be found"))
        })?;
        let written = write::heading(heading.level, title)
            .map_err(|why| EditError::invalid(format!("the title {why}")))?;
        let text = match heading.atx {
            true => written[heading.level + 1..].to_owned(),
            false => title.to_owned(),
        };
        splices.push(Splice {
            range: heading.text,
            text,
            expect: Expect::Bytes,
        });
    }

    if !request.fields.is_empty() || !request.clear.is_empty() {
        let kind = kind(item);
        let declared = schema.types.get(&kind).ok_or_else(|| {
            EditError::invalid(format!(
                "the schema declares no type `{kind}`, the type of this item, so Mara cannot \
                 check the values of its fields"
            ))
        })?;
        let groups = field_values(schema, &kind, declared, request.fields)?;
        let cleared = cleared(schema, &kind, declared, request.clear, &groups)?;
        table_end = edit_rows(text, item, &groups, &cleared, &mut splices)?;
    }

    let table_shift: isize = splices
        .iter()
        .filter(|splice| splice.range.end <= table_end)
        .map(|splice| splice.text.len() as isize - splice.range.len() as isize)
        .sum();
    let expected_end = table_end.saturating_add_signed(table_shift);
    let mut body_at = None;
    if let Some(given) = request.body {
        let eol = write::line_ending(text);
        let new_body = body_text(body(given)?, eol);
        let splice = match item.body.is_empty() {
            true => Splice {
                range: table_end..table_end,
                text: format!("{eol}{eol}{new_body}"),
                expect: Expect::Bytes,
            },
            false => Splice {
                range: item.body.clone(),
                text: new_body,
                expect: Expect::Bytes,
            },
        };
        if !already_written(text, &file.document, item, &splice.text) {
            write::check_html(&file.document, |at| item.body.contains(&at))
                .map_err(|why| EditError::misread(path, &why))?;
            body_at = Some(splices.len());
            splices.push(splice);
        }
    }

    // A block immediately below the table is also reported as a malformed row.
    // Replacing it could discard the row without changing the diagnostic count.
    if body_at.is_some() && !item.body.is_empty() {
        let gap = text[item.table.end..item.body.start].trim_matches([' ', '\t']);
        if matches!(gap, "\n" | "\r" | "\r\n") {
            return Err(EditError::new(
                write::UNREADABLE_EDIT,
                format!(
                    "{path}: put a blank line between the metadata table and the body before replacing it"
                ),
            ));
        }
    }

    // Stable, so rows added at the table's end come before a body inserted there.
    let mut order: Vec<usize> = (0..splices.len()).collect();
    order.sort_by_key(|&at| splices[at].range.start);
    let body_at = body_at.map(|at| order.iter().position(|&other| other == at).unwrap());
    let splices: Vec<Splice> = order.into_iter().map(|at| splices[at].clone()).collect();
    if splices
        .windows(2)
        .any(|pair| pair[0].range.end > pair[1].range.start)
    {
        return Err(EditError::invalid(format!(
            "{path}: the changes of this update overlap in the item's table; make them one at a \
             time"
        )));
    }
    let body_end = body_at.map(|at| {
        let shift: isize = splices[..at]
            .iter()
            .map(|splice| splice.text.len() as isize - splice.range.len() as isize)
            .sum();
        let start = splices[at].range.start.saturating_add_signed(shift);
        start + splices[at].text.len()
    });
    let old_problems = problems_of(path, file, item);
    let new = read_back(&mut ReadBack::knowing(snapshot), path, file, &splices, work)?;
    // Every change comes after the anchor, which stays where it is.
    let found = own_item(path, &new, item.span.start, body_end, old_problems)?;
    let files = match *new.contents == *file.contents {
        true => Vec::new(),
        false => {
            let updated = &new.document.items[found];
            if write::padded_end(&new.contents, updated.table.end) != expected_end
                || (body_at.is_none()
                    && new.contents[updated.body.clone()] != file.contents[item.body.clone()])
            {
                return Err(EditError::new(
                    write::UNREADABLE_EDIT,
                    format!(
                        "{path}: the update would move text between the table and body. Repair the table by hand"
                    ),
                ));
            }
            vec![WrittenFile {
                path: path.to_owned(),
                contents: new.contents.clone(),
                document: new.document.clone(),
                created: false,
            }]
        }
    };
    Ok(Written {
        item: summary(path, &new.document.items[found]),
        files,
        relation: None,
    })
}

/// A retry must cover the existing blocks and match through the last supplied line. Compare
/// beyond the blocks for trailing definitions and spaces, but never replace those page bytes.
fn already_written(
    text: &str,
    document: &crate::document::Document,
    item: &Item,
    body: &str,
) -> bool {
    let region = &text[item.table.end..item.region_end];
    region.match_indices(body).any(|(offset, _)| {
        let start = item.table.end + offset;
        let end = start + body.len();
        if start > item.body.start || end < item.body.end {
            return false;
        }
        let before = region[..offset].trim_end_matches([' ', '\t']);
        let after = text[end..item.region_end].trim_start_matches([' ', '\t']);
        before.ends_with(['\r', '\n'])
            && (after.is_empty() || after.starts_with(['\r', '\n']))
            && document.definition_boundary(text, item.table.end..item.body.start, start)
            && document.definition_boundary(text, item.body.end..item.region_end, end)
    })
}

/// The schema names of the fields that `clear` names for an item of type `kind`, declared as
/// `declared`. Refuses `Type`, `ID` and `Status`, which every item has, a required field, a
/// relation, a key the type does not declare, and a field that `fields` also sets.
fn cleared(
    schema: &Schema,
    kind: &str,
    declared: &TypeDecl,
    clear: &[String],
    fields: &[(String, Vec<String>)],
) -> Result<Vec<String>, EditError> {
    let mut names = Vec::with_capacity(clear.len());
    for given in clear {
        let name = label_name(given.trim());
        let shown = write::label(&name);
        if matches!(name.as_str(), "type" | "id" | "status") {
            return Err(EditError::invalid(format!(
                "`{}` cannot be cleared: every item has one",
                match name.as_str() {
                    "id" => "ID",
                    _ => &shown,
                }
            )));
        }
        if fields.iter().any(|(set, _)| *set == name) {
            return Err(EditError::new(
                "invalid-argument",
                format!(
                    "`{shown}` is both set and cleared: give one of `--field` and `--clear-field`"
                ),
            ));
        }
        match declared.fields.get(&name) {
            Some(field) if field.required => {
                return Err(EditError::invalid(format!(
                    "type `{kind}` requires `{shown}`, so its rows stay: give new values with \
                     `--field`"
                )));
            }
            Some(_) => names.push(name),
            None => return Err(unknown_field(schema, kind, declared, given, "remove")),
        }
    }
    Ok(names)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action<'a> {
    Keep,
    Set(&'a str),
    Remove,
}

/// Match each old row once. A missing physical line between readable rows breaks a run of
/// removals, even if both rows have the same key.
fn edit_rows(
    text: &str,
    item: &Item,
    groups: &[(String, Vec<String>)],
    cleared: &[String],
    splices: &mut Vec<Splice>,
) -> Result<usize, EditError> {
    let mut end = write::padded_end(text.as_bytes(), item.table.end);
    let mut values: HashMap<_, _> = groups
        .iter()
        .map(|(key, group)| (key.as_str(), group.iter()))
        .collect();
    for key in cleared {
        values.insert(key, [].iter());
    }
    let actions: Vec<_> = item
        .rows
        .iter()
        .map(|row| match values.get_mut(row.name.as_str()) {
            None => Action::Keep,
            Some(group) => group
                .next()
                .map_or(Action::Remove, |value| Action::Set(value)),
        })
        .collect();
    let mut at = 0;
    while at < actions.len() {
        let row = &item.rows[at];
        let first = at;
        at += 1;
        match actions[first] {
            Action::Keep => continue,
            Action::Set(value) => splices.push(write::set_value(row, value)),
            Action::Remove => {
                let header = row.span.start == item.table.start;
                while actions.get(at) == Some(&Action::Remove)
                    && item.rows[at].line
                        == item.rows[at - 1].line + 1 + usize::from(header && at == 1)
                {
                    at += 1;
                }
                let removed = &item.rows[first..at];
                let ambiguous = || {
                    EditError::invalid(format!(
                        "cannot remove the row at line {} without changing a malformed table row. Repair the table by hand",
                        row.line
                    ))
                };
                let promoted = if header {
                    let value = match actions.get(at) {
                        Some(Action::Keep) => None,
                        Some(Action::Set(value)) => Some(*value),
                        _ => return Err(ambiguous()),
                    };
                    let next = &item.rows[at];
                    at += 1;
                    Some((next, value))
                } else {
                    None
                };
                let splice = write::remove_rows(text, removed, promoted).ok_or_else(ambiguous)?;
                // A terminated suffix takes its own line endings. Append before the last
                // surviving one. At unterminated EOF append after the deletion instead.
                if splice.range.end > end {
                    end = text[..splice.range.start]
                        .trim_end_matches(['\r', '\n'])
                        .len();
                }
                splices.push(splice);
            }
        }
    }
    let eol = if end == text.len() {
        write::line_ending(text)
    } else {
        write::line_ending(&text[end..])
    };
    for (name, _) in groups {
        for value in values.remove(name.as_str()).unwrap() {
            splices.push(write::add_row_at(end, eol, name, value));
        }
    }
    Ok(end)
}
