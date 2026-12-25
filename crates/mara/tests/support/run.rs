//! One finished `mara --debug-stats` process. Each suite adds its own checks to it.

use serde_json::Value;

/// One finished `mara` process.
#[derive(Debug)]
pub struct Run {
    pub args: Vec<String>,
    pub status: i32,
    pub stdout: String,
    /// Without the stats line.
    pub stderr: String,
    pub stats: Value,
}

impl Run {
    /// Requires exit status 0.
    pub fn ok(self) -> Run {
        assert_eq!(self.status, 0, "mara {:?} failed: {self:#?}", self.args);
        self
    }

    /// Stdout as JSON.
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.stdout).unwrap_or_else(|error| {
            panic!(
                "mara {:?}: stdout is not JSON ({error}): {self:#?}",
                self.args
            )
        })
    }
}

/// The [`Run`] of a finished `mara --debug-stats` process.
pub fn finish(args: &[&str], output: std::process::Output) -> Run {
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    let (stderr, stats) = match stderr.trim_end_matches('\n').rsplit_once('\n') {
        Some((before, last)) => (format!("{before}\n"), last.to_owned()),
        None => (String::new(), stderr.trim_end().to_owned()),
    };
    let stats: Value = serde_json::from_str(&stats)
        .unwrap_or_else(|error| panic!("mara {args:?}: no stats line ({error}): {stderr}"));
    Run {
        args: args.iter().map(|a| (*a).to_owned()).collect(),
        status: output.status.code().expect("mara exits"),
        stdout: String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        stderr,
        stats,
    }
}
