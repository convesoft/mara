//! Run each Vitest module against a disposable workspace. Browser cases drive Playwright's
//! Chromium. Compare host results with CLI direct mode.

// The setup ends leftover processes by signal.
#![cfg(unix)]

#[allow(dead_code)]
#[path = "../support/corpus.rs"]
mod corpus;
mod fixtures;
#[path = "../support/grammars.rs"]
mod grammars;
#[path = "../support/legacy_project.rs"]
mod legacy_project;
mod node;
#[path = "../support/rule_projects.rs"]
mod rule_projects;

use node::Host;

/// The seed of the performance harness's corpora.
const SEED: u64 = 0x4D41_5241;

// @mara verifies REQ-BROWSER-LOCAL-WORKSPACE
#[test]
fn browser_workspace() {
    let host = Host::new();
    fixtures::workspace(&host);
    host.run("browser/workspace.test.ts");
}

// @mara verifies REQ-UNAVAILABLE-NOT-PARTIAL
#[test]
fn browser_unavailable() {
    let host = Host::new();
    fixtures::workspace(&host);
    fixtures::grammars(&host);
    fixtures::legacy(&host);
    fixtures::programs(&host);
    host.run("browser/unavailable.test.ts");
}

// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn browser_work_counters() {
    let host = Host::new();
    let corpus = corpus::Corpus::generate(1, SEED);
    fixtures::copy(corpus.root(), &host.fixture("corpus"));
    // The document of the first cluster, which the caller writes.
    let described = serde_json::json!({ "document": corpus.ids[0].1, "id": corpus.first_id });
    std::fs::write(host.fixture("corpus.json"), described.to_string()).unwrap();
    host.run("browser/work_counters.test.ts");
}

// @mara verifies REQ-PROGRAM-FAULTS-REPORTED
// @mara verifies REQ-SAME-RESULT-ON-EVERY-HOST
// @mara verifies REQ-BROWSER-LOCAL-WORKSPACE
// @mara verifies REQ-SCAN-HASH
#[test]
fn browser_programs() {
    let host = Host::new();
    fixtures::programs(&host);
    fixtures::facts(&host);
    host.run("browser/programs.test.ts");
}

// @mara verifies REQ-EXPLAIN-OUTCOMES
// @mara verifies REQ-SAME-RESULT-ON-EVERY-HOST
// @mara verifies REQ-BROWSER-LOCAL-WORKSPACE
#[test]
fn browser_explanations() {
    let host = Host::new();
    fixtures::programs(&host);
    host.run("browser/explanations.test.ts");
}

// @mara verifies REQ-EXPLAIN-OUTCOMES
// @mara verifies REQ-PROGRAM-FAULTS-REPORTED
// @mara verifies REQ-SAME-RESULT-ON-EVERY-HOST
// @mara verifies REQ-BROWSER-LOCAL-WORKSPACE
#[test]
fn browser_faults() {
    let host = Host::new();
    fixtures::programs(&host);
    host.run("browser/faults.test.ts");
}

// @mara verifies REQ-EVALUATION-TIME-LIMIT
// @mara verifies REQ-PROGRAM-FAULTS-REPORTED
// @mara verifies REQ-BROWSER-LOCAL-WORKSPACE
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
// @mara verifies REQ-SAME-RESULT-ON-EVERY-HOST
#[test]
fn browser_limits() {
    let host = Host::new();
    fixtures::programs(&host);
    host.run("browser/limits.test.ts");
}

// @mara verifies REQ-BROWSER-LOCAL-WORKSPACE
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
// @mara verifies REQ-SAME-RESULT-ON-EVERY-HOST
#[test]
fn browser_joins() {
    let host = Host::new();
    fixtures::programs(&host);
    host.run("browser/joins.test.ts");
}

// @mara verifies REQ-SAME-RESULT-ON-EVERY-HOST
#[test]
fn browser_corpus_programs() {
    let host = Host::new();
    let corpus = corpus::Corpus::generate(1, SEED);
    fixtures::copy(corpus.root(), &host.fixture("corpus"));
    let described = serde_json::json!({
        "gate_requirement": corpus.gate_requirement,
        "retired_requirement": corpus.retired_requirement,
        "candidate": corpus::CANDIDATE,
        "results": corpus::RESULTS,
    });
    std::fs::write(host.fixture("corpus.json"), described.to_string()).unwrap();
    host.run("browser/corpus.test.ts");
}

// @mara verifies REQ-NODE-LIBRARY
// @mara verifies REQ-BROWSER-LOCAL-WORKSPACE
// @mara verifies REQ-SAME-RESULT-ON-EVERY-HOST
#[test]
fn library_operations() {
    let host = Host::new();
    let corpus = corpus::Corpus::generate(1, SEED);
    fixtures::copy(corpus.root(), &host.fixture("corpus"));
    host.run("library/operations.test.ts");
}

// @mara verifies REQ-NODE-LIBRARY
// @mara verifies REQ-BROWSER-LOCAL-WORKSPACE
// @mara verifies REQ-SAME-RESULT-ON-EVERY-HOST
#[test]
fn library_parity() {
    let host = Host::new();
    let corpus = corpus::Corpus::generate(1, SEED);
    fixtures::copy(corpus.root(), &host.fixture("corpus"));
    fixtures::grammars(&host);
    fixtures::legacy(&host);
    host.run("library/parity.test.ts");
}

// @mara verifies REQ-NODE-LIBRARY
#[test]
fn library_types() {
    let host = Host::new();
    host.run("library/types.test.ts");
}

// @mara verifies REQ-NODE-LIBRARY
#[test]
fn library_timing() {
    let host = Host::new();
    fixtures::programs(&host);
    host.run("library/timing.test.ts");
}

// @mara verifies REQ-NODE-LIBRARY
#[test]
fn library_daemon() {
    let host = Host::new();
    fixtures::workspace(&host);
    host.run("library/daemon.test.ts");
}
