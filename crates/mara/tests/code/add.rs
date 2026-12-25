//! `code add` through the real CLI, with `HOME` and the per-user cache inside the test's temporary
//! directory and the fixture grammars served by the test on a loopback port. Only the ignored test
//! reaches another machine.

use std::fs;
use std::io::ErrorKind;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use serde_json::Value;
use socket2::{Domain, Socket, Type};

use crate::catalog::{Catalog, tests_path};
use crate::grammar::{at, links};
use crate::grammar_server::{GrammarServer, code_add};
use crate::grammars::{
    checksum, declaration, fixture, grammar_pin, test_query, tests_pin, version,
};
use crate::{Project, Tree, paused, unchanged};

const MARKED: &str = "// @mara implements REQ-LOGIN\npub fn login() {}\n";

/// Every file below `home`'s grammar cache.
pub fn cached(home: &Path) -> Vec<PathBuf> {
    fn walk(directory: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(directory) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            match path.is_dir() {
                true => walk(&path, out),
                false => out.push(path),
            }
        }
    }
    let mut out = Vec::new();
    walk(&home.join(".cache"), &mut out);
    out.sort();
    out
}

/// The tree without the configuration.
fn without_config(tree: &Tree) -> Tree {
    let mut tree = tree.clone();
    tree.remove(".mara/config.toml");
    tree
}

/// The `error.code` of a failed JSON result.
pub fn failure(project: &Project, args: &[&str], env: &[(&str, &Path)], status: i32) -> String {
    let mut all = vec!["--format", "json"];
    all.extend(args);
    let output = project.mara(&all, env).output().expect("run mara");
    assert_eq!(
        output.status.code(),
        Some(status),
        "mara {args:?}: {output:?}"
    );
    let result: Value = serde_json::from_slice(&output.stdout).expect("a JSON result");
    result["error"]["code"].as_str().unwrap().to_owned()
}

#[test]
fn adds_a_grammar_from_a_given_repository_and_holds_it_to_its_pin() {
    let server = GrammarServer::of("rust");
    let url = server.url();
    let mut project = Project::new(&["rust"]);
    let home = project.home();
    project.write("src/lib.rs", MARKED);
    let before = project.tree();

    let add = code_add("rust", &url);
    let result = project.json(&add, 0);
    let rust = fixture("rust");
    let (version, checksum) = (rust.version, rust.checksum());
    assert_eq!(result["checksum"], checksum.as_str(), "{result}");
    assert_eq!(result["repository"], url.as_str());
    assert_eq!(
        (&result["fetched"], &result["pinned"]),
        (&Value::Bool(true), &Value::Bool(true))
    );
    assert_eq!(server.connections(), 2, "one connection per file");
    let directory = rust.directory(&home);
    let wasm = fs::read(directory.join("grammar.wasm")).unwrap();
    assert_eq!(wasm, rust.wasm);
    let tags = fs::read(directory.join("tags.scm")).unwrap();
    assert_eq!(tags, rust.tags);
    assert_eq!(cached(&home).len(), 2, "no temporary file is left");
    let config = project.read(".mara/config.toml");
    let pin = format!(
        "[code.languages.rust]\ninclude = [\"src/**/*.rs\"]\ncomment_prefixes = [\"//\", \"///\", \"*\"]\n\
         {}\n",
        grammar_pin(version, &checksum, Some(&url))
    );
    assert!(config.contains(&pin), "{config}");
    let after = project.tree();
    unchanged(
        &without_config(&before),
        &without_config(&after),
        "code add",
    );
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [at("src/lib.rs", 2, Some("login"), 1)],
        "the marker has a declaration endpoint"
    );

    // Again: cached and pinned, nothing fetched or written.
    let again = project.json(&["code", "add", "rust"], 0);
    assert_eq!(
        (&again["fetched"], &again["pinned"]),
        (&Value::Bool(false), &Value::Bool(false))
    );
    assert_eq!(server.connections(), 2);
    unchanged(&after, &project.tree(), "code add of a cached pin");

    // A copy of the project with an empty cache, the server now serving other bytes.
    let mut copy = Project::new(&["rust"]);
    copy.write(".mara/config.toml", &config);
    copy.write("src/lib.rs", MARKED);
    let copy_home = copy.home();
    let mut changed = fixture("rust");
    changed.tags.extend_from_slice(b"\n; changed\n");
    server.serve_grammar(changed);
    let copied = copy.tree();
    let output = copy.mara(&["code", "add", "rust"], &[]).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("error[checksum-mismatch]") && stderr.contains(&checksum),
        "{stderr}"
    );
    assert_eq!(cached(&copy_home), Vec::<PathBuf>::new(), "nothing cached");
    unchanged(&copied, &copy.tree(), "a refused fetch");

    // A cached file changed after `code add`: every read falls back, and nothing connects.
    let connections = server.connections();
    fs::write(
        directory.join("tags.scm"),
        [tags.as_slice(), b"\n"].concat(),
    )
    .unwrap();
    let line = config
        .lines()
        .position(|line| line.starts_with("grammar = "))
        .unwrap() as u64
        + 1;
    let problems = project.problems();
    assert!(
        problems.contains(&(
            "unavailable-grammar".to_owned(),
            ".mara/config.toml".to_owned(),
            line
        )),
        "{problems:?}"
    );
    assert_eq!(project.code_links("REQ-LOGIN"), ["src/lib.rs:1"]);
    assert_eq!(server.connections(), connections, "a read fetches nothing");
}

/// A language that the configuration lacks, added beside others: their declarations stay as they are
/// written.
#[test]
fn adds_a_missing_language_beside_declared_ones() {
    let project = Project::new(&["rust", "python"]);
    let before = project.read(".mara/config.toml");
    let added = project.add_grammar("yaml");
    assert_eq!(added["pinned"], true, "{added}");
    let yaml = fixture("yaml");
    let repository = added["repository"].as_str();
    let declared = declaration("yaml", &["**/*.yml", "**/*.yaml"])
        + &grammar_pin(yaml.version, &yaml.checksum(), repository);
    let config = project.read(".mara/config.toml");
    assert_eq!(config, format!("{before}{declared}\n"));
}

#[test]
fn rejects_other_repositories_before_a_connection() {
    let server = GrammarServer::start();
    let port = server.url().rsplit(':').next().unwrap().to_owned();
    let mut project = Project::new(&["rust"]);
    let home = project.home();
    let before = project.tree();
    for url in [
        "http://example.com/grammars".to_owned(),
        "https://example.org:abc/grammars".to_owned(),
        "https://example.org:65536/grammars".to_owned(),
        format!("http://localhost:{port}"),
        format!("ftp://127.0.0.1:{port}"),
    ] {
        let args = code_add("rust", &url);
        assert_eq!(
            failure(&project, &args, &[], 2),
            "invalid-argument",
            "{url}"
        );
    }
    let url = server.url();
    for args in [
        &["code", "add", "rust", "--repository", &url][..],
        &["code", "add", "rust", "--version", version("rust")],
        &["code", "add", "Rust"],
    ] {
        assert_eq!(
            failure(&project, args, &[], 2),
            "invalid-argument",
            "{args:?}"
        );
    }
    assert_eq!(server.connections(), 0);
    assert_eq!(cached(&home), Vec::<PathBuf>::new());
    unchanged(&before, &project.tree(), "rejected arguments");
}

/// The count of the test server itself, on which the tests that nothing is fetched rest.
#[test]
fn the_server_counts_every_connection_before_one_from_a_reused_port() {
    let server = GrammarServer::start();
    let to: SocketAddr = (server.url().strip_prefix("http://").unwrap())
        .parse()
        .unwrap();
    let socket = || Socket::new(Domain::IPV4, Type::STREAM, None).unwrap();
    let bound = |address: SocketAddr| {
        let socket = socket();
        socket.set_reuse_address(true).unwrap();
        socket.bind(&address.into()).unwrap();
        socket
    };
    // Both sockets hold the port before either connects. A port that `connect` chose can still have
    // a closed connection to another address in TIME_WAIT, and `bind` then refuses it.
    let first = bound(([127, 0, 0, 1], 0).into());
    let from = first.local_addr().unwrap().as_socket().unwrap();
    let reused = bound(from);
    first.connect(&to.into()).unwrap();
    // Closing resets the connection, so none from this port to the server is left when `reused`
    // connects.
    first.set_linger(Some(Duration::ZERO)).unwrap();
    assert_eq!(server.connections_before(first.into()), 0);
    let taken = socket().bind(&from.into()).unwrap_err();
    assert_eq!(taken.kind(), ErrorKind::AddrInUse, "the port is still held");

    // The server serves this connection until it closes, and accepts the next one only then.
    let earlier = TcpStream::connect(to).unwrap();
    reused.connect(&to.into()).unwrap();
    assert_eq!(reused.local_addr().unwrap().as_socket(), Some(from));
    let closing = thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        drop(earlier);
    });
    assert_eq!(server.connections_before(reused.into()), 1);
    closing.join().unwrap();
    assert_eq!(server.connections(), 1);
}

#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "needs the catalog hook of debug builds"
)]
fn adds_from_the_catalog_and_declares_a_language_the_configuration_lacks() {
    let server = GrammarServer::of("rust");
    let mut project = Project::bare();
    project.run(&["project", "init"], 0);
    let home = project.home();
    let before = project.tree();

    // A language the shipped catalog lacks, without a repository, is refused.
    assert_eq!(
        failure(&project, &["code", "add", "unlisted"], &[], 1),
        "unknown-grammar"
    );
    unchanged(&before, &project.tree(), "a language the catalog lacks");

    let shipped = Catalog::new(&server, &["rust"]);
    let mut wrong = Catalog::new(&server, &["rust"]);
    wrong.set("rust", "checksum", format!("blake3:{}", "ab".repeat(32)));
    let wrong = wrong.write();
    let env = [("MARA_TEST_GRAMMAR_CATALOG", wrong.path())];
    assert_eq!(
        failure(&project, &["code", "add", "rust"], &env, 1),
        "checksum-mismatch"
    );
    assert_eq!(cached(&home), Vec::<PathBuf>::new());
    unchanged(&before, &project.tree(), "a catalog checksum mismatch");

    let file = shipped.write();
    let env = [("MARA_TEST_GRAMMAR_CATALOG", file.path())];
    assert_eq!(
        failure(&project, &["code", "add", "python"], &env, 1),
        "unknown-grammar"
    );
    let output = project
        .mara(&["--format", "json", "code", "add", "rust"], &env)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["repository"], Value::Null, "{result}");
    let config = project.read(".mara/config.toml");
    let declared = format!(
        "\n[code]\nformat_version = 1\n\n[code.languages.rust]\ninclude = [\"**/*.rs\"]\n\
         comment_prefixes = [\"//\", \"///\"]\n{}\n",
        fixture("rust").pin()
    );
    assert!(config.ends_with(&declared), "{config}");
    assert!(config.starts_with(&String::from_utf8(before[".mara/config.toml"].0.clone()).unwrap()));
    project.write("src/lib.rs", MARKED);
    project.write(
        "docs/req.mara.md",
        format!(
            "# Requirements\n\n{}",
            crate::item(1, "Requirement", "REQ-LOGIN", "", "Users log in.")
        ),
    );
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [at("src/lib.rs", 2, Some("login"), 1)]
    );
}

/// A project that pins a grammar only, then the catalog's test query, then that of another commit, which
/// a second machine gets from the pin.
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "needs the catalog hook of debug builds"
)]
fn adds_the_test_query_of_the_catalog_or_a_given_commit_and_holds_it_to_its_pin() {
    let server = GrammarServer::of("rust");
    let first = test_query("rust");
    let second = [&first[..], b"; fixed\n"].concat();
    let (old, new) = ("1a".repeat(20), "2b".repeat(20));
    let path = |commit: &str| tests_path("rust", commit);
    server.serve(&path(&old), first.clone());
    server.serve(&path(&new), second.clone());
    let plain = Catalog::new(&server, &["rust"]).write();
    let with_tests = |checksum: &str| {
        let mut catalog = Catalog::new(&server, &["rust"]);
        catalog.set_tests("rust", &old, checksum);
        catalog.write()
    };
    let mut project = Project::new(&["rust"]);
    let home = project.home();
    let add = |project: &Project, catalog: &tempfile::NamedTempFile, args: &[&str]| -> Value {
        let env = [("MARA_TEST_GRAMMAR_CATALOG", catalog.path())];
        let args = [&["--format", "json", "code", "add", "rust"], args].concat();
        let output = project.mara(&args, &env).output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    };
    let result = add(&project, &plain, &[]);
    assert_eq!(result["tests"], Value::Null, "{result}");
    let only_grammar = project.read(".mara/config.toml");

    // A query that the catalog's checksum does not hold for is not pinned.
    let wrong = with_tests(&checksum(b"other"));
    let before = project.tree();
    let env = [("MARA_TEST_GRAMMAR_CATALOG", wrong.path())];
    assert_eq!(
        failure(&project, &["code", "add", "rust"], &env, 1),
        "checksum-mismatch"
    );
    unchanged(&before, &project.tree(), "a test query mismatch");
    assert!(!home.join(".cache/mara/tests").exists());

    // The grammar is pinned and cached already: only the query is fetched and pinned.
    let catalog = with_tests(&checksum(&first));
    let connections = server.connections();
    let result = add(&project, &catalog, &[]);
    assert_eq!(result["fetched"], false, "{result}");
    let tests = |commit: &str, tests: &[u8], fetched: bool| {
        serde_json::json!({
            "commit": commit, "checksum": checksum(tests), "fetched": fetched
        })
    };
    assert_eq!(result["tests"], tests(&old, &first, true), "{result}");
    assert_eq!(result["pinned"], true, "{result}");
    assert_eq!(server.connections(), connections + 1);
    let line = |commit: &str, tests: &[u8]| tests_pin(commit, &checksum(tests)) + "\n";
    let config = project.read(".mara/config.toml");
    assert_eq!(config.replace(&line(&old, &first), ""), only_grammar);
    let again = add(&project, &catalog, &[]);
    assert_eq!(again["tests"], tests(&old, &first, false), "{again}");
    assert_eq!(again["pinned"], false, "{again}");
    assert_eq!(server.connections(), connections + 1);

    // Another commit is trusted on first use and replaces the pin.
    let result = add(&project, &catalog, &["--tests", &new]);
    assert_eq!(result["tests"], tests(&new, &second, true), "{result}");
    let pinned = project.read(".mara/config.toml");
    assert_eq!(
        pinned,
        config.replace(&line(&old, &first), &line(&new, &second))
    );

    // Another machine gets the pinned query, and refuses another in its place.
    fs::remove_dir_all(home.join(".cache")).unwrap();
    let result = add(&project, &catalog, &[]);
    assert_eq!(result["tests"], tests(&new, &second, true), "{result}");
    assert_eq!(result["pinned"], false, "{result}");
    fs::remove_dir_all(home.join(".cache")).unwrap();
    server.serve(&path(&new), first.clone());
    let env = [("MARA_TEST_GRAMMAR_CATALOG", catalog.path())];
    assert_eq!(
        failure(&project, &["code", "add", "rust"], &env, 1),
        "checksum-mismatch"
    );
    assert_eq!(
        failure(
            &project,
            &["code", "add", "rust", "--tests", &"3c".repeat(20)],
            &env,
            1
        ),
        "fetch-failed"
    );
    assert_eq!(
        failure(
            &project,
            &["code", "add", "rust", "--tests", "main"],
            &env,
            2
        ),
        "invalid-argument"
    );
    assert_eq!(project.read(".mara/config.toml"), pinned);
}

/// A grammar pin in a form that `code add` cannot edit, from before test queries: another machine
/// still gets the grammar, and the configuration stays as it is.
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "needs the catalog hook of debug builds"
)]
fn a_pinned_grammar_in_another_form_is_fetched_without_a_test_query() {
    let server = GrammarServer::of("rust");
    let commit = "1a".repeat(20);
    let query = test_query("rust");
    server.serve(&tests_path("rust", &commit), query.clone());
    let mut catalog = Catalog::new(&server, &["rust"]);
    catalog.set_tests("rust", &commit, &checksum(&query));
    let catalog = catalog.write();
    let env = [("MARA_TEST_GRAMMAR_CATALOG", catalog.path())];

    let mut project = Project::bare();
    project.run(&["project", "init"], 0);
    let home = project.home();
    let config = format!(
        "{}\n[code]\nformat_version = 1\n\n[code.languages]\nrust.include = [\"src/**/*.rs\"]\n\
         rust.comment_prefixes = [\"//\"]\n\
         rust.{}\n",
        project.read(".mara/config.toml"),
        fixture("rust").pin()
    );
    project.write(".mara/config.toml", &config);
    assert_eq!(
        failure(
            &project,
            &["code", "add", "rust", "--tests", &commit],
            &env,
            1
        ),
        "unreadable-edit"
    );
    assert_eq!(cached(&home), Vec::<PathBuf>::new());
    let output = project
        .mara(&["code", "add", "rust"], &env)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("no test query was pinned"), "{stdout}");
    assert_eq!(project.read(".mara/config.toml"), config);
    assert_eq!(cached(&home).len(), 2);
    assert!(!home.join(".cache/mara/tests").exists());
}

#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "needs the pause points of debug builds"
)]
fn refuses_a_configuration_changed_at_the_pause_before_step_2() {
    let server = GrammarServer::of("rust");
    let url = server.url();
    let mut project = Project::new(&["rust"]);
    let home = project.home();
    let theirs = format!(
        "{}\n# changed by another program\n",
        project.read(".mara/config.toml")
    );
    let args = code_add("rust", &url);
    let (output, pauses) = paused(&project, &args, |held| {
        if held.is_empty() {
            project.write(".mara/config.toml", &theirs);
        }
    });
    assert_eq!(pauses.first().map(String::as_str), Some(""), "{pauses:?}");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error[changed-file]"), "{stderr}");
    assert_eq!(project.read(".mara/config.toml"), theirs);
    // The project's files are as the other program left them; the per-user cache keeps the
    // verified files, which the message names.
    let rust = fixture("rust");
    let directory = rust.directory(&home);
    assert!(
        stderr.contains(&directory.display().to_string()),
        "{stderr}"
    );
    assert!(!stderr.contains("nothing was written"), "{stderr}");
    let wasm = fs::read(directory.join("grammar.wasm")).unwrap();
    assert_eq!(wasm, rust.wasm);
    let tags = fs::read(directory.join("tags.scm")).unwrap();
    assert_eq!(tags, rust.tags);
    assert_eq!(cached(&home).len(), 2);
}

#[test]
fn holds_every_spelling_of_the_pinned_repository_to_its_pin() {
    let server = GrammarServer::of("rust");
    let url = server.url();
    let mut project = Project::new(&["rust"]);
    let home = project.home();
    project.json(&code_add("rust", &url), 0);
    fs::remove_dir_all(home.join(".cache")).unwrap();
    let mut changed = fixture("rust");
    changed.tags.extend_from_slice(b"\n; changed\n");
    server.serve_grammar(changed);
    let before = project.tree();
    let upper = url.replacen("http://", "HTTP://", 1);
    for spelled in [
        format!("{url}/"),
        format!("{url}//"),
        upper.clone(),
        format!("{upper}/"),
    ] {
        let args = code_add("rust", &spelled);
        assert_eq!(
            failure(&project, &args, &[], 1),
            "checksum-mismatch",
            "{spelled}"
        );
        assert_eq!(cached(&home), Vec::<PathBuf>::new(), "{spelled}");
        unchanged(&before, &project.tree(), &spelled);
    }
}

#[test]
fn refuses_before_a_connection_a_pin_it_cannot_write_in_place() {
    let server = GrammarServer::of("rust");
    let url = server.url();
    let mut project = Project::bare();
    project.run(&["project", "init"], 0);
    let home = project.home();
    let config = project.read(".mara/config.toml");
    project.write(
        ".mara/config.toml",
        format!(
            "{config}\n[code]\nformat_version = 1\nlanguages = {{ rust = {{ include = \
             [\"src/**/*.rs\"], comment_prefixes = [\"//\"] }} }}\n"
        ),
    );
    let before = project.tree();
    let args = code_add("rust", &url);
    assert_eq!(failure(&project, &args, &[], 1), "unreadable-edit");
    assert_eq!(server.connections(), 0);
    assert_eq!(cached(&home), Vec::<PathBuf>::new());
    unchanged(
        &before,
        &project.tree(),
        "a pin that cannot be written in place",
    );
}

#[test]
fn refuses_a_file_that_is_no_valid_module_and_an_unusable_proxy() {
    let server = GrammarServer::start();
    let mut invalid = fixture("rust");
    // The magic and the version of WebAssembly, then a section that is cut short.
    invalid.wasm = b"\0asm\x01\0\0\0\x01\x05ab".to_vec();
    server.serve_grammar(invalid);
    let url = server.url();
    let mut project = Project::new(&["rust"]);
    let home = project.home();
    let before = project.tree();
    let args = code_add("rust", &url);
    assert_eq!(failure(&project, &args, &[], 1), "fetch-failed");
    assert_eq!(cached(&home), Vec::<PathBuf>::new());
    unchanged(&before, &project.tree(), "an invalid module");

    let connections = server.connections();
    let socks = format!("socks5://{}", url.trim_start_matches("http://"));
    // `NO_PROXY` exempting the host changes nothing: a redirect could leave it.
    for (variable, proxy, exempt) in [
        ("ALL_PROXY", socks.as_str(), None),
        ("https_proxy", "socks5h://127.0.0.1:1", None),
        ("HTTP_PROXY", socks.as_str(), Some("127.0.0.1")),
    ] {
        let mut env = vec![(variable, Path::new(proxy))];
        env.extend(exempt.map(|host| ("NO_PROXY", Path::new(host))));
        let output = project.mara(&args, &env).output().unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let scheme = proxy.split("://").next().unwrap();
        assert!(
            stderr.contains("error[fetch-failed]")
                && stderr.contains(variable)
                && stderr.contains(scheme),
            "{stderr}"
        );
    }
    assert_eq!(
        server.connections(),
        connections,
        "an unusable proxy connects to nothing"
    );
    unchanged(&before, &project.tree(), "an unusable proxy");
}

/// A grammar whose tags queries are in several repositories, as TypeScript's are.
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "needs the catalog hook of debug builds"
)]
fn adds_a_grammar_with_several_tags_queries() {
    let server = GrammarServer::start();
    let text = String::from_utf8(fixture("typescript").tags).unwrap();
    let (own, base) = text.split_once("\n\n(\n  (comment)* @doc").unwrap();
    let base = format!("(\n  (comment)* @doc{base}");
    server.serve("/own/tags.scm", format!("{own}\n").into());
    server.serve("/base/tags.scm", base.into());
    let mut catalog = Catalog::new(&server, &["typescript"]);
    let urls = ["own", "base"].map(|part| format!("{}/{part}/tags.scm", server.url()));
    catalog.set("typescript", "tags", urls.to_vec());
    let catalog = catalog.write();
    let project = Project::new(&["typescript"]);
    let env = [("MARA_TEST_GRAMMAR_CATALOG", catalog.path())];
    let added = project
        .mara(&["code", "add", "typescript"], &env)
        .output()
        .unwrap();
    assert_eq!(added.status.code(), Some(0), "{added:?}");
    project.write(
        "web/login.ts",
        "// @mara implements REQ-LOGIN\nexport function login(): void {}\n\
         // @mara implements REQ-LOGIN\nexport interface Session {}\n",
    );
    let path = "web/login.ts";
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [
            at(path, 2, Some("login"), 1),
            at(path, 4, Some("Session"), 3)
        ]
    );
}

/// The built-in catalog pins the fixture grammars, at their release tags or a commit, and the
/// test queries at their commits: the ignored test below
/// confirms that the real repositories serve those files.
#[test]
fn the_built_in_catalog_pins_the_fixture_grammars() {
    let catalog: toml::Table =
        toml::from_str(include_str!("../../src/cli/code/catalog.toml")).unwrap();
    let languages = catalog["languages"].as_table().unwrap();
    for (language, entry) in languages {
        let grammar = fixture(language);
        let version = grammar.version;
        assert_eq!(entry["version"].as_str(), Some(version), "{language}");
        let pinned = grammar.checksum();
        assert_eq!(entry["checksum"].as_str(), Some(&*pinned), "{language}");
        let shown = |commit: &str, path: &str| {
            let show = std::process::Command::new("git")
                .args(["show", &format!("{commit}:{path}")])
                .current_dir(env!("CARGO_MANIFEST_DIR"))
                .output()
                .unwrap();
            assert!(show.status.success(), "{language}: {show:?}");
            show.stdout
        };
        let is_commit =
            |part: &str| part.len() == 40 && part.bytes().all(|b| b.is_ascii_hexdigit());
        // One of Mara's own files at a commit, or a file of the grammar at its release or a commit.
        let serves = |url: &str, contents: &[u8]| {
            let own = url.strip_prefix("https://raw.githubusercontent.com/convesoft/mara/");
            match own.and_then(|own| own.split_once('/')) {
                Some((commit, path)) => {
                    assert!(shown(commit, path) == contents, "{language}: {url}")
                }
                None => {
                    let released = url.contains(&format!("/v{version}/"));
                    assert!(
                        released || url.split('/').any(is_commit),
                        "{language}: {url}"
                    );
                }
            }
        };
        serves(entry["wasm"].as_str().unwrap(), &grammar.wasm);
        // The later tags queries are those of the grammars that this one extends.
        serves(entry["tags"][0].as_str().unwrap(), &grammar.tags);
        if let Some(tests) = entry.get("tests") {
            let query = shown(
                tests["commit"].as_str().unwrap(),
                &format!("queries/{language}/tests.scm"),
            );
            assert_eq!(
                tests["checksum"].as_str(),
                Some(&*checksum(&query)),
                "{language}"
            );
        }
    }
}

/// `code update` knows an outdated pin only by the list of the catalog, so a checksum that a commit
/// of the catalog gave and this one does not must be on it.
// @mara enforces ADR-CATALOG-LISTS-REPLACED-PINS
#[test]
fn the_catalog_lists_every_checksum_it_replaced() {
    const PATH: &str = "crates/mara/src/cli/code/catalog.toml";
    let git = |args: &[&str]| {
        let output = std::process::Command::new("git")
            .args(args)
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    let checksums = |entry: &toml::Value| -> Vec<String> {
        [Some(entry), entry.get("tests")]
            .into_iter()
            .flatten()
            .filter_map(|pin| Some(pin.get("checksum")?.as_str()?.to_owned()))
            .collect()
    };
    let parse = |text: &str| -> toml::Table { toml::from_str(text).unwrap() };
    let now = parse(include_str!("../../src/cli/code/catalog.toml"));
    let log = git(&["log", "--format=%H", "--", PATH]);
    let mut replaced = 0;
    for commit in log.lines() {
        let then = parse(&git(&["show", &format!("{commit}:{PATH}")]));
        for (language, entry) in then["languages"].as_table().unwrap() {
            let current = &now["languages"][language];
            for checksum in checksums(entry) {
                if checksums(current).contains(&checksum) {
                    continue;
                }
                let listed = current.get("superseded").and_then(|list| list.as_array());
                let checksum = toml::Value::String(checksum);
                assert!(
                    listed.is_some_and(|list| list.contains(&checksum)),
                    "{language}: `superseded` lacks {checksum} of {commit}"
                );
                replaced += 1;
            }
        }
    }
    assert!(replaced > 0, "the history of {PATH} is missing");
}

/// Each language of the built-in catalog, added from its real repository. The Dry run job of
/// release.yml runs it before each release. It connects to the catalog's hosts.
#[test]
#[ignore = "fetches the catalog's grammars from their real repositories"]
fn adds_each_catalog_language_from_its_real_repository() {
    let catalog = include_str!("../../src/cli/code/catalog.toml");
    let entries: toml::Table = toml::from_str(catalog).unwrap();
    let languages =
        (catalog.lines()).filter_map(|line| line.strip_prefix("[languages.")?.strip_suffix(']'));
    for language in languages {
        let (path, sample, declaration) = match language {
            "rust" => ("src/lib.rs", MARKED, "login"),
            "css" => (
                "web/login.css",
                "/* @mara implements REQ-LOGIN */\n.login {}\n",
                ".login",
            ),
            "html" => (
                "templates/login.html",
                "<!-- @mara implements REQ-LOGIN -->\n<form action=\"/login\"></form>\n",
                "form",
            ),
            "python" => (
                "scripts/login.py",
                "# @mara implements REQ-LOGIN\ndef login():\n    pass\n",
                "login",
            ),
            "go" => (
                "login.go",
                "package login\n\n// @mara implements REQ-LOGIN\nfunc Login() {}\n",
                "Login",
            ),
            "javascript" => (
                "scripts/login.mjs",
                "// @mara implements REQ-LOGIN\nexport function login() {}\n",
                "login",
            ),
            "typescript" => (
                "web/login.ts",
                "// @mara implements REQ-LOGIN\nexport abstract class Login {}\n",
                "Login",
            ),
            "shell" => (
                "scripts/login.sh",
                "# @mara implements REQ-LOGIN\nlogin() { :; }\n",
                "login",
            ),
            "lean" => (
                "Proofs/Login.lean",
                "-- @mara implements REQ-LOGIN\ntheorem login : True := trivial\n",
                "login",
            ),
            "postgres" => (
                "db/login.sql",
                "-- @mara implements REQ-LOGIN\nCREATE TABLE auth.login (id int);\n",
                "auth.login",
            ),
            "apex" => (
                "force-app/main/default/triggers/Login.trigger",
                "// @mara implements REQ-LOGIN\ntrigger Login on User (before insert) {}\n",
                "Login",
            ),
            "yaml" => (
                ".github/workflows/login.yml",
                "jobs:\n  # @mara implements REQ-LOGIN\n  login:\n    needs: build\n",
                "login",
            ),
            other => panic!("add a marked sample of {other} to this test"),
        };
        let project = Project::new(&[]);
        project.write(path, sample);
        let result = project.json(&["code", "add", language], 0);
        assert_eq!(result["fetched"], true, "{language}: {result}");
        let pins_tests = entries["languages"][language].get("tests").is_some();
        assert_eq!(result["tests"].is_object(), pins_tests, "{result}");
        let found = links(&project, "REQ-LOGIN", "implemented_by");
        assert_eq!(found.len(), 1, "{language}: {found:?}");
        assert_eq!(
            found[0].2,
            Value::from(declaration),
            "{language}: {found:?}"
        );
    }
}
