//! `project fix`: REQ-ONE-FIX-OPERATION in `docs/authoring/index.mara.md`.
//!
//! It refuses a project whose configuration or schema has an error, as every operation but
//! validation does; the problems of documents are what it repairs.

use std::fmt::Write as _;

use mara::write;
use mara_engine::fix::{self, Repair};

use super::author::session::{Edit, Session};
use super::{Context, Failure, Operation, Response, Run, SUCCESS};

pub const PROJECT: Operation = Operation {
    words: &["project", "fix"],
    summary: "Repairs what hand edits leave: items without an anchor, missing separators and blank \
              lines, setext headings, bare-ID relation values, and stale link paths and text.",
    arguments: &[],
    options: &[],
    run: Run::Document(project_fix),
};

// @mara implements REQ-ONE-FIX-OPERATION
/// Repairs every problem that fix may repair, in one edit of the documents that have any.
fn project_fix(context: &mut Context, _: &super::Args) -> Result<Response, Failure> {
    let session = Session::open(context, Edit::Fix)?;
    let snapshot = &session.generation.snapshot;
    let plan = fix::plan(snapshot, &mut write::new_mid).map_err(|error| {
        Failure::new(
            "io-error",
            format!("cannot read random bits for a new MID: {error}"),
        )
    })?;
    let files = plan.len();
    let mut batch = session.batch();
    let mut repairs = Vec::new();
    for fix in plan {
        let path = &snapshot.documents()[fix.document].path;
        batch.document(path, &fix.splices, context.work)?;
        repairs.extend(fix.repairs);
    }
    batch.apply(context.work)?;
    Ok(respond(&repairs, files))
}

/// The result: the repairs, as many as a result shows, and how many there are in how many files.
fn respond(repairs: &[Repair], files: usize) -> Response {
    let shown = fix::shown(repairs);
    let mut human = String::new();
    for repair in &repairs[..shown] {
        writeln!(
            human,
            "{}:{}: fixed[{}]: {}",
            repair.path, repair.line, repair.code, repair.message
        )
        .expect("writing to a String cannot fail");
    }
    if shown < repairs.len() {
        writeln!(human, "and {} more", repairs.len() - shown)
            .expect("writing to a String cannot fail");
    }
    let summary = match (repairs.len(), files) {
        (0, _) => "nothing to fix".to_owned(),
        (1, _) => "fixed 1 problem in 1 file".to_owned(),
        (count, 1) => format!("fixed {count} problems in 1 file"),
        (count, files) => format!("fixed {count} problems in {files} files"),
    };
    writeln!(
        human,
        "{summary}; `mara project validate` reports what is left"
    )
    .expect("writing to a String cannot fail");
    Response {
        json: fix::to_json(repairs),
        human,
        status: SUCCESS,
    }
}
