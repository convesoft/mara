//! The documents of a 0.3.0 project: the `*.mara.md` files that its include patterns match, read
//! with 0.3.0's pattern syntax, brace alternatives and character classes included, and that no
//! `.gitignore` file ignores. As in the input inventory, `.git`, symbolic links and other
//! projects' roots are skipped. 0.3.0 also read a document below a directory whose name is not
//! UTF-8. The conversion cannot read it, so such a document refuses the project.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use globset::{Glob, GlobBuilder, GlobSet, GlobSetBuilder};
use ignore::Match;
use ignore::gitignore::Gitignore;
use mara_engine::config::LEGACY_CONFIG_PATH;
use mara_engine::diagnostic::Diagnostic;
use mara_engine::work::WorkCounts;

use crate::inputs::compile_gitignore;
use crate::project::recognize;
use crate::write::{Basis, WriteLock};

/// The `.gitignore` files that apply to a directory, root first, each with its directory.
type Ignores = Vec<(PathBuf, Arc<Gitignore>)>;

/// The document paths of the locked 0.3.0 project, relative to its root, in path order.
pub fn documents(
    lock: &WriteLock,
    root: &Path,
    include: &[(String, usize)],
    work: &mut WorkCounts,
) -> Result<Vec<String>, Vec<Diagnostic>> {
    let patterns = patterns(include)?;
    let mut found = Vec::new();
    let mut problems = Vec::new();
    let mut pending: Vec<(PathBuf, Ignores)> = vec![(PathBuf::new(), Vec::new())];
    while let Some((directory, mut ignores)) = pending.pop() {
        let shown = match directory.to_string_lossy() {
            shown if shown.is_empty() => ".".into(),
            shown => shown,
        };
        let listed = fs::read_dir(root.join(&directory)).and_then(|entries| {
            entries
                .map(|entry| {
                    let entry = entry?;
                    Ok((entry.file_name(), entry.file_type()?))
                })
                .collect::<std::io::Result<Vec<_>>>()
        });
        let mut entries = match listed {
            Ok(entries) => entries,
            Err(_) if !can_hold(include, &directory) => continue,
            Err(error) => {
                let message = format!(
                    "cannot list {shown}, so the conversion could miss a document there: {error}"
                );
                problems.push(Diagnostic::error("io-error", &*shown, 1, message));
                continue;
            }
        };
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        if entries
            .iter()
            .any(|(name, kind)| name == ".gitignore" && kind.is_file())
        {
            let file = directory.join(".gitignore");
            if let Some(path) = file.to_str() {
                match Basis::read(lock, path, work) {
                    Ok((Some(contents), _)) => match compile_gitignore(&contents) {
                        Ok(gitignore) => ignores.push((directory.clone(), Arc::new(gitignore))),
                        Err((line, reason)) => {
                            problems.push(Diagnostic::error(
                                "unsupported-gitignore",
                                path,
                                line,
                                reason,
                            ));
                            continue;
                        }
                    },
                    Ok((None, _)) => {}
                    Err(error) => {
                        problems.push(error.diagnostic());
                        continue;
                    }
                }
            } else if let Ok(contents) = fs::read(root.join(&file))
                && let Ok(gitignore) = compile_gitignore(&contents)
            {
                // One that cannot be applied hides nothing: each document below is reported.
                ignores.push((directory.clone(), Arc::new(gitignore)));
            }
        }
        for (name, kind) in entries {
            if name == ".git" || kind.is_symlink() {
                continue;
            }
            let at = directory.join(&name);
            let path = at.to_string_lossy();
            if kind.is_dir() {
                if ignored(&ignores, &at, true) {
                    continue;
                }
                match recognize(&root.join(&at)) {
                    Ok(None) => pending.push((at, ignores.clone())),
                    Ok(Some(_)) => {}
                    // Each document below is reported, so nothing there is missed.
                    Err(_) if at.to_str().is_none() => pending.push((at, ignores.clone())),
                    Err(error) => {
                        let message = format!(
                            "cannot tell whether {path} is another project's root, so the \
                             conversion could miss a document there: {error}"
                        );
                        problems.push(Diagnostic::error(error.code(), &*path, 1, message));
                    }
                }
            } else if kind.is_file()
                && name.to_str().is_some_and(|name| name.ends_with(".mara.md"))
                && patterns.is_match(&at)
                && !ignored(&ignores, &at, false)
            {
                match at.to_str() {
                    Some(path) => found.push(path.to_owned()),
                    None => {
                        let message = format!(
                            "{path} is below a directory whose name is not UTF-8, so the \
                             conversion cannot read it: rename the directory"
                        );
                        problems.push(Diagnostic::error("io-error", &*path, 1, message));
                    }
                }
            }
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    found.sort();
    Ok(found)
}

/// Whether a document can lie below `directory`. Always so for a UTF-8 name. Below another, only a
/// pattern whose parts match those of the path, with a part left for the document, can match.
fn can_hold(include: &[(String, usize)], directory: &Path) -> bool {
    directory.to_str().is_some()
        || include.iter().any(|(pattern, _)| {
            let mut parts = pattern.split('/');
            for name in directory {
                let Some(part) = parts.next() else {
                    return false;
                };
                if part.contains("**") {
                    return true;
                }
                // Alternatives or a class that hold a `/` leave a part that is no pattern.
                let Ok(glob) = Glob::new(part) else {
                    return true;
                };
                if !glob.compile_matcher().is_match(name) {
                    return false;
                }
            }
            parts.next().is_some()
        })
}

/// [`crate::inputs::ignored`] for a path that need not be UTF-8: its bytes are matched, as 0.3.0
/// and Git match them.
fn ignored(ignores: &Ignores, path: &Path, is_dir: bool) -> bool {
    let matched = ignores.iter().rev().find_map(|(directory, gitignore)| {
        let relative = path.strip_prefix(directory).unwrap_or(path);
        match gitignore.matched(relative, is_dir) {
            Match::None => None,
            found => Some(found.is_ignore()),
        }
    });
    matched.unwrap_or(false)
}

/// The include patterns as 0.3.0 matched them: `*` and `?` within one path part.
fn patterns(include: &[(String, usize)]) -> Result<GlobSet, Vec<Diagnostic>> {
    let mut builder = GlobSetBuilder::new();
    for (pattern, line) in include {
        match GlobBuilder::new(pattern).literal_separator(true).build() {
            Ok(glob) => {
                builder.add(glob);
            }
            Err(error) => {
                let message =
                    format!("the include pattern `{pattern}` is not a 0.3.0 pattern: {error}");
                return Err(vec![Diagnostic::error(
                    "invalid-value",
                    LEGACY_CONFIG_PATH,
                    *line,
                    message,
                )]);
            }
        }
    }
    builder.build().map_err(|error| {
        let message = format!("the include patterns cannot be read: {error}");
        vec![Diagnostic::error(
            "invalid-value",
            LEGACY_CONFIG_PATH,
            1,
            message,
        )]
    })
}
