//! One lock and snapshot per edit. Check the entire batch before writing its first file.

use std::time::SystemTime;

use mara::inputs::{CodeReads, Generation, Inputs};
use mara::write::{Basis, FileWrite, WriteLock};
use mara_engine::authoring::WrittenFile;
use mara_engine::code::CodeEdit;
use mara_engine::document::Document;
use mara_engine::fix::DocumentFix;
use mara_engine::snapshot::ParsedFile;
use mara_engine::work::WorkCounts;
use mara_engine::write::{Misread, ReadBack, Splice, UNREADABLE_EDIT};

use super::{Context, Failure};

pub enum Edit {
    Single(CodeReads),
    Fix,
    Move,
    Rename,
}

pub struct Session {
    lock: WriteLock,
    pub inputs: Inputs,
    pub generation: Generation,
    now: SystemTime,
    edit: Edit,
}

impl Session {
    // @mara implements REQ-WRITERS-SERIALIZED
    pub fn open(context: &mut Context, edit: Edit) -> Result<Self, Failure> {
        let root = context.root()?;
        let lock = WriteLock::take(&root)?;
        let mut inputs = context.inputs(root);
        let project = inputs.project(context.now, context.work);
        if project.has_errors() {
            let message = match edit {
                Edit::Move | Edit::Rename => {
                    "the project's configuration or schema has errors, so \
                    Mara edits none of its documents until they are fixed"
                }
                Edit::Single(_) | Edit::Fix => {
                    "the project's configuration or schema has errors, so \
                    Mara reads none of its documents or its schema until they are fixed"
                }
            };
            return Err(Failure {
                diagnostics: project.diagnostics.clone(),
                ..Failure::new("invalid-project", message.to_owned())
            });
        }
        let code = match edit {
            Edit::Single(code) => code,
            Edit::Move | Edit::Fix => CodeReads::None,
            Edit::Rename => CodeReads::Scan,
        };
        let generation = inputs.generation(context.now, context.work, code);
        // @mara implements REQ-RENAME-ID
        // @mara implements REQ-DELETE-ITEM
        // A basic scan can mistake a string for a target or miss a real marker.
        if let Some(layer) = &generation.code
            && !layer.fallbacks.is_empty()
        {
            let message = "Mara cannot verify all code markers, so nothing was written. \
                           Retry with `mara --no-daemon` where the pinned grammars can parse every code file.";
            return Err(Failure {
                diagnostics: layer.fallbacks.clone(),
                ..Failure::new(mara::grammar::UNAVAILABLE_GRAMMAR, message.to_owned())
            });
        }
        Ok(Session {
            lock,
            inputs,
            generation,
            now: context.now,
            edit,
        })
    }

    pub fn batch(&self) -> Batch<'_> {
        Batch {
            session: self,
            read_back: ReadBack::knowing(&self.generation.snapshot),
            files: Vec::new(),
            parsed: Vec::new(),
        }
    }
}

pub struct Batch<'a> {
    session: &'a Session,
    read_back: ReadBack<'a>,
    files: Vec<FileWrite>,
    parsed: Vec<(String, ParsedFile)>,
}

impl Batch<'_> {
    // @mara implements ADR-READ-BACK-EVERY-EDIT
    pub fn document(
        &mut self,
        path: &str,
        splices: &[Splice],
        work: &mut WorkCounts,
    ) -> Result<&Document, Failure> {
        let snapshot = &self.session.generation.snapshot;
        let empty = ParsedFile::default();
        let old = match snapshot.document(path) {
            Some(index) => &*snapshot.documents()[index].file,
            None => &empty,
        };
        let result = self.read_back.edit(old, splices, work);
        self.prepare(path, result)
    }

    pub fn repair(&mut self, fix: &DocumentFix, work: &mut WorkCounts) -> Result<(), Failure> {
        let document = &self.session.generation.snapshot.documents()[fix.document];
        let result = self.read_back.repair(&document.file, fix, work);
        self.prepare(&document.path, result)?;
        Ok(())
    }

    fn prepare(
        &mut self,
        path: &str,
        result: Result<ParsedFile, Misread>,
    ) -> Result<&Document, Failure> {
        let new = result.map_err(|misread| {
            let what = match self.session.edit {
                Edit::Fix => "repairs",
                _ => "edit",
            };
            Failure {
                diagnostics: vec![misread.diagnostic(path)],
                ..Failure::new(UNREADABLE_EDIT, format!(
                    "the {what} of {path} would not read back as written, so nothing was written: {}",
                    misread.message
                ))
            }
        })?;
        let basis = match self.session.edit {
            Edit::Fix => self
                .session
                .inputs
                .basis(path)
                .expect("a document of the snapshot"),
            _ => self.session.inputs.basis(path).unwrap_or(Basis::Absent),
        };
        Ok(self.checked(path, basis, new))
    }

    /// The engine already read a single-file authoring edit back and checked its item. Takes the
    /// contents and the document of `file`.
    pub(super) fn written(&mut self, file: &mut WrittenFile) {
        let basis = if file.created {
            Basis::Absent
        } else {
            self.session
                .inputs
                .basis(&file.path)
                .expect("a document of the snapshot")
        };
        self.checked(
            &file.path,
            basis,
            ParsedFile {
                contents: std::mem::take(&mut file.contents),
                document: std::mem::take(&mut file.document),
            },
        );
    }

    fn checked(&mut self, path: &str, basis: Basis, new: ParsedFile) -> &Document {
        self.files.push(FileWrite {
            path: path.to_owned(),
            basis,
            contents: new.contents.to_vec(),
        });
        self.parsed.push((path.to_owned(), new));
        &self.parsed.last().expect("just pushed").1.document
    }

    /// Code edits are checked by the marker scan in `code::rename`.
    pub fn code(&mut self, edit: CodeEdit) {
        self.files.push(FileWrite {
            basis: self
                .session
                .inputs
                .basis(&edit.path)
                .unwrap_or(Basis::Absent),
            path: edit.path,
            contents: edit.contents,
        });
    }

    // @mara implements REQ-INTERRUPTED-EDIT-LOSES-NOTHING
    // @mara implements REQ-REFUSED-EDIT-CHANGES-NOTHING
    pub fn apply(self, work: &mut WorkCounts) -> Result<(), Failure> {
        if !self.files.is_empty() {
            let session = self.session;
            session
                .inputs
                .apply(&session.lock, &self.files, self.parsed, session.now, work)?;
        }
        Ok(())
    }
}
