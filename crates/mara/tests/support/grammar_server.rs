//! A grammar repository of a test: HTTP/1.1 on a loopback port, serving the files the test gives
//! it and counting the connections it accepts.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// The fixture grammars: language, version, and the `.wasm` file's name in its directory.
pub const GRAMMARS: &[(&str, &str, &str)] = &[
    ("apex", "3.0.2", "tree-sitter-apex.wasm"),
    ("css", "0.25.0", "tree-sitter-css.wasm"),
    ("go", "0.25.0", "tree-sitter-go.wasm"),
    ("rust", "0.24.2", "tree-sitter-rust.wasm"),
    ("python", "0.25.0", "tree-sitter-python.wasm"),
    ("html", "0.23.2", "tree-sitter-html.wasm"),
    ("javascript", "0.25.0", "tree-sitter-javascript.wasm"),
    ("typescript", "0.23.2", "tree-sitter-typescript.wasm"),
    ("shell", "0.25.1", "tree-sitter-bash.wasm"),
    ("yaml", "0.7.2", "tree-sitter-yaml.wasm"),
    ("lean", "0.1.0-f5ff94e", "tree-sitter-lean-lazy.wasm"),
    ("postgres", "19.0.0", "tree-sitter-postgres.wasm"),
];

/// The `.wasm` and `tags.scm` of the fixture grammar of `language`, and its version. The tags query
/// is Mara's own in `queries/` where the grammar's release has none.
pub fn fixture(language: &str) -> (Vec<u8>, Vec<u8>, &'static str) {
    let (_, version, wasm) = GRAMMARS
        .iter()
        .find(|(name, ..)| *name == language)
        .expect("a fixture grammar");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let directory = root.join("tests/fixtures/grammars").join(language);
    let wasm = std::fs::read(directory.join(wasm)).unwrap();
    let own = root.join("../../queries").join(language).join("tags.scm");
    let tags = std::fs::read(directory.join("tags.scm"))
        .or_else(|_| std::fs::read(own))
        .unwrap();
    (wasm, tags, version)
}

/// A running server, stopped on drop.
pub struct GrammarServer {
    port: u16,
    files: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    /// The connections accepted.
    accepted: Arc<AtomicUsize>,
    /// The connections that [`GrammarServer::connections`] made itself.
    sentinels: AtomicUsize,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl GrammarServer {
    /// A server on `127.0.0.1` at a free port, serving nothing yet.
    #[allow(clippy::new_without_default, reason = "each server binds a new port")]
    pub fn start() -> GrammarServer {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
        let port = listener.local_addr().unwrap().port();
        let files = Arc::new(Mutex::new(HashMap::new()));
        let accepted = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let (files, accepted, stop) = (files.clone(), accepted.clone(), stop.clone());
            thread::spawn(move || {
                while let Ok((stream, _)) = listener.accept() {
                    if stop.load(Ordering::SeqCst) {
                        return;
                    }
                    accepted.fetch_add(1, Ordering::SeqCst);
                    answer(stream, &files);
                }
            })
        };
        GrammarServer {
            port,
            files,
            accepted,
            sentinels: AtomicUsize::new(0),
            stop,
            thread: Some(thread),
        }
    }

    /// The repository's URL, without a final `/`.
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Serves `contents` at `path`, which starts with `/`.
    pub fn serve(&self, path: &str, contents: Vec<u8>) {
        self.files.lock().unwrap().insert(path.to_owned(), contents);
    }

    /// Serves `wasm` and `tags` in the layout of a given repository.
    pub fn serve_grammar(&self, language: &str, version: &str, wasm: Vec<u8>, tags: Vec<u8>) {
        self.serve(&format!("/{language}/{version}/grammar.wasm"), wasm);
        self.serve(&format!("/{language}/{version}/tags.scm"), tags);
    }

    /// The connections made so far, its own aside.
    pub fn connections(&self) -> usize {
        self.connections_before(
            TcpStream::connect(("127.0.0.1", self.port)).expect("connect to the server"),
        )
    }

    /// The connections made before `sentinel`, a new connection to this server. It sends a request
    /// and waits for the answer: the listen queue is first in, first out, and the server answers one
    /// connection at a time, so every connection completed before, also one its client closed at
    /// once, has been accepted and counted. The address of `sentinel` cannot show that, because the
    /// system can give it the port of an earlier connection.
    pub fn connections_before(&self, mut sentinel: TcpStream) -> usize {
        (sentinel.set_read_timeout(Some(Duration::from_secs(10)))).expect("set a read timeout");
        sentinel
            .write_all(b"GET /sentinel HTTP/1.1\r\n\r\n")
            .expect("send a request to the server");
        (sentinel.read_to_end(&mut Vec::new())).expect("the server answers the connection");
        let sentinels = self.sentinels.fetch_add(1, Ordering::SeqCst) + 1;
        self.accepted.load(Ordering::SeqCst) - sentinels
    }
}

impl Drop for GrammarServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Reads one request's head and answers it with the file at its path, or 404, and closes.
fn answer(mut stream: TcpStream, files: &Mutex<HashMap<String, Vec<u8>>>) {
    let mut head = Vec::new();
    let mut byte = [0];
    while !head.ends_with(b"\r\n\r\n") && head.len() < 64 * 1024 {
        match stream.read(&mut byte) {
            Ok(1) => head.push(byte[0]),
            _ => return,
        }
    }
    let head = String::from_utf8_lossy(&head);
    let path = head.split(' ').nth(1).unwrap_or_default().to_owned();
    let found = files.lock().unwrap().get(&path).cloned();
    let (status, body) = match found {
        Some(body) => ("200 OK", body),
        None => ("404 Not Found", b"not found".to_vec()),
    };
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nContent-Type: application/octet-stream\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(&body);
    let _ = stream.flush();
}
