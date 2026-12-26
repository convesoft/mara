//! A pause point whose marker cannot be examined, through the debug binary (ADR-DEBUG-PAUSE-POINT):
//! the writer cannot know that the test let it go on, so it refuses the edit.

#![cfg(debug_assertions)]

use std::fs;
use std::os::unix::fs::symlink;
use std::thread;
use std::time::{Duration, Instant};

use crate::{Project, finish, item, mid};

#[test]
fn a_pause_marker_that_cannot_be_examined_refuses_the_edit() {
    let args = ["item", "update", "REQ-A", "--body", "New."];
    // 0: the pause before step 2; 1: the pause before the file's second check.
    for stop in [0, 1] {
        let project = Project::new();
        let requirement = item(&mid(1), "Requirement", "REQ-A", "A", &[], "A.");
        project.write("docs/a.mara.md", &crate::document("A", &[requirement]));
        let before = project.tree();

        // The writer reaches its marker through a link, which the test replaces in one step by a
        // link to itself.
        let pauses = Project::directory("mara-pause-");
        fs::create_dir(pauses.path("markers")).unwrap();
        let link = pauses.path("link");
        symlink("markers", &link).unwrap();
        symlink("link", pauses.path("loop")).unwrap();
        let paused = pauses.path("markers/paused");

        let mut child = crate::command(&project.root(), &args)
            .env("MARA_TEST_PAUSE", &link)
            .spawn()
            .expect("start mara");
        let deadline = Instant::now() + Duration::from_secs(120);
        let mut count = 0;
        while child.try_wait().unwrap().is_none() {
            if Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("mara neither pauses nor ends at {stop}");
            }
            if paused.exists() && count <= stop {
                if count == stop {
                    fs::rename(pauses.path("loop"), &link).unwrap();
                } else {
                    fs::remove_file(&paused).unwrap();
                }
                count += 1;
            }
            thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(count, stop + 1, "the writer did not reach pause {stop}");
        let run = finish(&args, child.wait_with_output().unwrap()).refused("io-error");
        let cause = std::io::Error::from_raw_os_error(libc::ELOOP).to_string();
        assert!(run.message().contains(&cause), "{run:#?}");
        project.unchanged(&before, &format!("pause {stop}"));
    }
}
