//! `--output <file>`: every row of a result in a file instead of on stdout (REQ-OUTPUT-FILE in
//! `docs/hosts.mara.md`). Only the CLI has the option (ADR-OUTPUT-CLI-ONLY).

use std::io::{self, Write};

use mara_engine::diagnostic::Diagnostic;
use mara_engine::read;

use super::read::respond;
use super::{Context, Failure, Kind, Opt, Response};

// @mara implements ADR-OUTPUT-CLI-ONLY
/// `--output <file>`: where the rows go.
pub const OUTPUT: Opt = Opt {
    name: "output",
    value: "file",
    help: "Writes every row to this file, relative to the working directory, as a JSON array \
           that `--input <name>=@<file>` takes.",
    repeatable: false,
    required: false,
    kind: Kind::Output,
    check: |value| match value {
        "" => Err("an empty text names no file".to_owned()),
        _ => Ok(()),
    },
};

// @mara implements REQ-OUTPUT-FILE
/// Replaces `file`, which an argument names from the client's directory, with what `write` gives,
/// the JSON array of `rows` rows. The response says so and holds the `diagnostics`, never a row.
pub fn save(
    context: &Context,
    file: &str,
    rows: usize,
    diagnostics: &[Diagnostic],
    write: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<Response, Failure> {
    mara::write::replace_file(&context.cwd()?.join(file), write).map_err(|error| {
        Failure::new(
            "io-error",
            format!("cannot write {file}: {error}, so nothing was written"),
        )
    })?;
    let plural = if rows == 1 { "" } else { "s" };
    let human = |out: &mut String| out.push_str(&format!("wrote {rows} row{plural} to {file}\n"));
    let json = read::output_json(file, rows, diagnostics);
    Ok(respond(json, human, diagnostics, None))
}
