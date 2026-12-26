//! The `project convert` cases of interrupted edits: a conversion stopped at each file it writes,
//! in each of the four ways, then rerun (ADR-CONVERSION-RERUN).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::Command;
use std::thread;

use crate::file_limit::limit_file_size;
use crate::{Project, Step, Tree};

const MIDS: [&str; 3] = [
    "01M7FX0D000000000000000001",
    "01M7FX0D000000000000000002",
    "01M7FX0D000000000000000003",
];

/// Items with relations and mentions across three directories.
fn fixture() -> Project {
    let project = Project::empty();
    project.write(
        ".mara/project.toml",
        "format_version = 3\n\n[project]\nname = \"stops\"\nschema = \".mara/schema.yaml\"\n\n[content]\ninclude = [\"**/*.mara.md\"]\n",
    );
    project.write(
        ".mara/schema.yaml",
        "format_version: 3\nflavours:\n  requirement:\n    description: An obligation.\n    use_when: [x]\n    avoid_when: []\n    distinguish_from: {}\n    id_prefix: REQ-\n    body: required\n    fields:\n      status: {type: enum, values: [draft]}\nrelations:\n  depends_on:\n    description: Needs.\n    source: [requirement]\n    target: [requirement]\n    inverse: required_by\n  related_to:\n    description: Related.\n    source: [requirement]\n    target: [requirement]\n    symmetric: true\n",
    );
    let item = |id: &str, mid: &str, metadata: &str, body: &str| {
        format!(
            "# {id}\n\n:::mara requirement {id}\n:mid: {mid}\n:title: Item {id}\n:status: draft\n{metadata}\n{body}\n:::\n"
        )
    };
    project.write(
        "one/a.mara.md",
        item("REQ-1", MIDS[0], ":depends_on: REQ-2\n", "Names [[REQ-3]]."),
    );
    project.write(
        "two/b.mara.md",
        item(
            "REQ-2",
            MIDS[1],
            ":required_by: REQ-3\n:related_to: REQ-1\n",
            "Names [[REQ-1]].",
        ),
    );
    project.write(
        "three/c.mara.md",
        item("REQ-3", MIDS[2], "", "Names [[depends_on:REQ-1]]."),
    );
    project
}

/// The files that the conversion of `project`, a copy of [`fixture`], writes, in its order: the
/// report file, each document in path order, the schema, and the configuration last.
fn order(project: &Project) -> Vec<String> {
    let order = project.order();
    let expected = [
        ".mara/conversion-report.json",
        "one/a.mara.md",
        "three/c.mara.md",
        "two/b.mara.md",
        ".mara/schema.toml",
        ".mara/config.toml",
    ];
    assert_eq!(order, expected, "the pauses of a conversion");
    order
}

/// The tree of an uninterrupted conversion of a copy of `project`.
fn uninterrupted(project: &Project) -> Tree {
    let copy = project.copy();
    copy.convert();
    copy.tree()
}

/// Pads the document at `path` with narrative, so that its new contents are larger than those of
/// every other file the conversion writes.
fn pad(project: &Project, path: &str) {
    let mut text = project.read(path);
    text.push_str(&format!("\n{}\n", "Padding narrative. ".repeat(1000)));
    project.write(path, text);
}

/// The conversion with its file size limited to `limit` bytes, `SIGXFSZ` ignored or not.
fn limited(project: &Project, limit: usize, ignore: bool) -> Command {
    let mut command = project.command(&["project", "convert"]);
    limit_file_size(&mut command, limit, ignore);
    command
}

/// Before F the new contents, F and after it the former ones.
pub fn assert_stopped_at(project: &Project, base: &Tree, new: &Tree, order: &[String], at: usize) {
    let tree = project.tree();
    for (index, path) in order.iter().enumerate() {
        let expected = if index < at {
            new.get(path)
        } else {
            base.get(path)
        };
        assert_eq!(tree.get(path), expected, "{path}, stopped at {}", order[at]);
    }
}

/// Killed by the kernel while it writes F's temporary file, and the same with the write failing
/// with `EFBIG`; F is the report file or a document.
#[test]
fn stopped_by_the_file_size_limit_at_each_file_then_rerun() {
    let order = order(&fixture());
    for ignore in [false, true] {
        for at in 0..order.len() - 2 {
            let project = fixture();
            if at > 0 {
                pad(&project, &order[at]);
            }
            let base = project.tree();
            let new = uninterrupted(&project);
            let size = |path: &str| new[path].len();
            let limit = size(&order[at]) - 1;
            for (index, path) in order.iter().enumerate() {
                if index != at && at > 0 {
                    assert!(size(path) <= limit, "{path} is larger than {}", order[at]);
                }
            }
            let mut conversion = limited(&project, limit, ignore);
            match ignore {
                false => {
                    let output = conversion.output().expect("run mara");
                    let signal = output.status.signal();
                    let place = &order[at];
                    assert_eq!(signal, Some(libc::SIGXFSZ), "at {place}: {output:?}");
                }
                true => {
                    let run = crate::finish(conversion.spawn().expect("start mara"));
                    assert_eq!(run.status, 1, "{run:?}");
                    assert_eq!(run.diagnostics()[0].0, order[at]);
                    assert_eq!(project.temporary_files(), Vec::<String>::new());
                }
            }
            assert_stopped_at(&project, &base, &new, &order, at);
            assert!(project.is_legacy());
            project.convert();
            assert_eq!(project.tree(), new, "rerun after a stop at {}", order[at]);
        }
    }
}

/// F changed by another program while the writer waits at its pause point, F not the first
/// file.
#[test]
fn stopped_by_a_file_changed_at_its_pause_point_then_rerun() {
    let base_project = fixture();
    let order = order(&base_project);
    let base = base_project.tree();
    let new = uninterrupted(&base_project);
    for at in 1..order.len() {
        let project = base_project.copy();
        let path = order[at].as_str();
        let changed = match base.get(path) {
            Some(bytes) => format!("{}\nChanged by the test.\n", String::from_utf8_lossy(bytes)),
            None => "changed by the test\n".to_owned(),
        };
        let run = project.paused(project.command(&["project", "convert"]), |paused, _| {
            if paused == path {
                project.write(path, &changed);
            }
            Step::Go
        });
        let run = run.unwrap();
        assert_eq!((run.status, run.code()), (1, "changed-file"), "{run:?}");
        assert_eq!(run.diagnostics()[0].0, path);
        let mut stopped = base.clone();
        stopped.insert(path.to_owned(), changed.clone().into_bytes());
        assert_stopped_at(&project, &stopped, &new, &order, at);
        assert_eq!(project.temporary_files(), Vec::<String>::new());
        // The rerun converts the project as the other program left it.
        let edited;
        let expected = match base.contains_key(path) {
            true => {
                let reference = base_project.copy();
                reference.write(path, &changed);
                reference.convert();
                edited = reference.tree();
                &edited
            }
            false => &new,
        };
        if path == ".mara/config.toml" {
            fs::remove_file(project.path(path)).unwrap();
        }
        assert!(project.is_legacy(), "stopped at {path}");
        project.convert();
        assert_eq!(&project.tree(), expected, "rerun after a stop at {path}");
    }
}

/// Makes a directory writable again on drop, also when the test fails, so that the project can
/// be removed.
pub struct MadeWritable(pub PathBuf);

impl Drop for MadeWritable {
    fn drop(&mut self) {
        let made = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
        if !thread::panicking() {
            made.unwrap();
        }
    }
}

/// F's rename fails: its directory is not writable.
#[test]
fn stopped_by_a_failed_rename_at_each_file_then_rerun() {
    assert_ne!(
        unsafe { libc::geteuid() },
        0,
        "a failed rename needs a user without CAP_DAC_OVERRIDE; run the test as another user"
    );
    let base_project = fixture();
    let order = order(&base_project);
    let base = base_project.tree();
    let new = uninterrupted(&base_project);
    for at in 0..order.len() {
        let project = base_project.copy();
        let path = order[at].as_str();
        let directory = project.path(path).parent().unwrap().to_owned();
        let directory = MadeWritable(directory);
        let run = project.paused(project.command(&["project", "convert"]), |paused, _| {
            if paused == path {
                fs::set_permissions(&directory.0, fs::Permissions::from_mode(0o555)).unwrap();
            }
            Step::Go
        });
        drop(directory);
        let run = run.unwrap();
        assert_eq!((run.status, run.code()), (1, "io-error"), "{run:?}");
        assert_eq!(run.diagnostics()[0].0, path);
        assert_stopped_at(&project, &base, &new, &order, at);
        assert!(project.is_legacy());
        project.convert();
        assert_eq!(project.tree(), new, "rerun after a stop at {path}");
    }
}
