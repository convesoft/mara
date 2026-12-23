//! Markers in Apex classes, triggers and anonymous scripts, owned by the declarations that
//! `queries/apex/tags.scm` finds with the published grammar, which `code add` pins.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::declarations;
use crate::grammar::{at, links, unavailable};
use crate::grammar_server::{GrammarServer, fixture};
use crate::{LOAD_MS, Project};

/// The table that `code add apex` writes, without its pin.
const APEX: &str = r#"
[code.languages.apex]
include = ["**/*.cls", "**/*.trigger", "**/*.apex"]
comment_prefixes = ["//", "*"]
"#;

/// Markers above annotated and overloaded declarations, and marker-like text in strings.
const CLASS: &str = r"// @mara implements REQ-LOGIN
@RestResource(urlMapping='/login // @mara implements REQ-LOGIN')
global with sharing class Login {
    // @mara implements REQ-LOGIN
    public Login() {}

    /**
     * Signs a user in.
     * @mara implements REQ-LOGIN
     */
    @AuraEnabled(cacheable=true)
    public static void enter(String name) {
        String s = 'https://example.com // @mara implements REQ-LOGIN';
        String t = '''
        // @mara implements REQ-LOGIN
        ''';
    }

    // @mara implements REQ-AUDIT
    @AuraEnabled @Deprecated
    // @mara implements REQ-LOGIN
    @TestVisible
    public static void enter(String name, String password) {}

    // @mara implements REQ-LOGIN
    public String name { get; set; }

    // @mara implements REQ-AUDIT
    @TestVisible
    private class Session {
        void renew() {} // @mara implements REQ-LOGIN
    }
    // @mara implements REQ-LOGIN
    enum State { OPEN, CLOSED }
    // @mara implements REQ-LOGIN
    interface Store { void put(); }
}
";

const TRIGGER: &str = "// Copyright\n\n// @mara implements REQ-LOGIN\n\
                       trigger LoginTrigger on User (before insert, after update) {\n    \
                       // @mara implements REQ-LOGIN\n    Login.enter('a // @mara implements REQ-LOGIN');\n}\n";

const SCRIPT: &str = "// @mara implements REQ-LOGIN\nLogin.enter('a');\n\
                      // @mara implements REQ-LOGIN\nvoid again(Integer times) {}\nagain(2);\n";

/// A project with a class, a trigger and a script.
fn project() -> Project {
    let project = Project::new();
    project.write("force-app/classes/Login.cls", CLASS);
    project.write("force-app/triggers/Login.trigger", TRIGGER);
    project.write("scripts/login.apex", SCRIPT);
    project
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn owns_markers_in_classes_triggers_and_scripts() {
    let project = project();
    let server = GrammarServer::start();
    let (wasm, tags, version) = fixture("apex");
    server.serve_grammar("apex", version, wasm, tags);
    let from = ["--repository", &server.url(), "--version", version];
    project.json(&[&["code", "add", "apex"], &from[..]].concat(), 0);
    assert!(project.read(".mara/config.toml").contains(APEX));
    assert_eq!(project.problems(), []);
    let class = "force-app/classes/Login.cls";
    let trigger = "force-app/triggers/Login.trigger";
    let script = "scripts/login.apex";
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [
            at(class, 2, Some("Login"), 1),
            at(class, 5, Some("Login"), 4),
            at(class, 11, Some("enter"), 9),
            at(class, 20, Some("enter"), 21),
            // A property is no declaration of its own.
            at(class, 2, Some("Login"), 25),
            at(class, 31, Some("renew"), 31),
            at(class, 34, Some("State"), 33),
            at(class, 36, Some("Store"), 35),
            at(trigger, 4, Some("LoginTrigger"), 3),
            at(trigger, 4, Some("LoginTrigger"), 5),
            at(script, 1, None, 1),
            at(script, 4, Some("again"), 3),
        ]
    );
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [
            at(class, 20, Some("enter"), 19),
            at(class, 29, Some("Session"), 28),
        ]
    );

    // `get` returns each overload with its annotations.
    let trigger = project.json(&["get", &format!("{trigger}:3")], 0);
    assert_eq!(trigger["node"]["declaration"], "LoginTrigger");
    let load = (LOAD_MS.0, Path::new(LOAD_MS.1));
    let mut mcp = project.mcp_with(&[load]);
    let mut get = |node: String| mcp.call("get", json!({"node": node}));
    let lines: Vec<&str> = CLASS.split_inclusive('\n').collect();
    for (line, first, last) in [(8, 11, 17), (11, 11, 17), (19, 20, 23), (23, 20, 23)] {
        let got = get(format!("{class}:{line}"));
        let node = json!({"kind": "code", "path": class, "line": first, "declaration": "enter"});
        assert_eq!(got["node"], node, "line {line}");
        assert_eq!(got["content"], lines[first - 1..last].concat());
    }
    let whole = get(format!("{script}:2"));
    assert_eq!(whole["node"]["declaration"], Value::Null);
    assert_eq!(whole["content"], SCRIPT);
}

// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn apex_falls_back_without_its_grammar() {
    let mut project = project();
    let config = project.read(".mara/config.toml");
    project.write(".mara/config.toml", config + APEX);
    let (grammar, line) = project.install_grammar("apex");
    fs::remove_dir_all(grammar).unwrap();
    let result = project.json(&["relation", "list", "REQ-AUDIT"], 0);
    let found = unavailable(&result);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((&*found[0].0, found[0].1), (".mara/config.toml", line));
    assert!(found[0].2.contains("`mara code add apex`"), "{found:?}");
    let class = "force-app/classes/Login.cls";
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [at(class, 19, None, 19), at(class, 28, None, 28)]
    );
}

/// Each way to write an Apex test, and methods that only look like one.
const TESTS: &str = r"// @mara verifies REQ-LOGIN-AUDIT
@IsTest
private class LoginTest {
    @TestSetup static void prepare() {}
    // @mara verifies REQ-LOGIN
    @IsTest
    // @mara verifies REQ-LOGIN
    static void works() {
        // @mara verifies REQ-LOGIN
        check();
    }
    @istest(SeeAllData=true) static void inAnotherCase() {}
    @TestVisible @IsTest static void last() {}
    // @mara verifies REQ-AUDIT
    static testMethod void legacy() {}
    TESTMETHOD static void legacyFirst() {}
    @IsTest static testMethod void both() {}
    @TestVisible static void check() {}
    static void isTest() { String s = '@IsTest static void quoted() {}'; }
    // @IsTest static void commented() {}
}
";

// @mara verifies REQ-TEST-DECLARATIONS
// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn each_apex_test_is_one_row_with_its_class_its_lines_and_its_markers() {
    let mut project = declarations::project();
    let config = project.read(".mara/config.toml");
    project.write(".mara/config.toml", config + APEX);
    project.install_grammar("apex");
    let path = "force-app/classes/LoginTest.cls";
    project.write(path, TESTS);
    assert_eq!(declarations::found(&project), []);
    project.install_tests("apex");
    let test = |first, last, name| declarations::at(path, first, last, "LoginTest", name);
    assert_eq!(
        declarations::found(&project),
        [
            test(6, 11, "works"),
            test(12, 12, "inAnotherCase"),
            test(13, 13, "last"),
            test(15, 15, "legacy"),
            test(16, 16, "legacyFirst"),
            test(17, 17, "both"),
        ]
    );
    // One of them has both forms, and is one test all the same.
    assert!(
        declarations::execute(&project, "occurrences")
            .iter()
            .all(|row| row.2 == 1)
    );
    for (id, line, name, sources) in [
        ("REQ-LOGIN", 6, "works", &[5, 7, 9][..]),
        ("REQ-AUDIT", 15, "legacy", &[14]),
        ("REQ-LOGIN-AUDIT", 2, "LoginTest", &[1]),
    ] {
        let expected: Vec<_> = (sources.iter())
            .map(|&source| at(path, line, Some(name), source))
            .collect();
        assert_eq!(links(&project, id, "verified_by"), expected);
    }
}
