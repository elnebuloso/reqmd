mod common;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use common::Library;
use serde_json::Value;

/// A `reqmd browser` at work on a port of its own, ended with the test.
struct Serving {
    child: Child,
    address: String,
}

impl Serving {
    fn start(folder: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_reqmd"))
            .args(["browser", "--port", "0"])
            .arg(folder)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.as_mut().unwrap())
            .read_line(&mut line)
            .unwrap();
        let address = line.split_once("http://").expect("an address").1;
        let address = address.split(',').next().unwrap().to_string();
        Serving { child, address }
    }

    fn get(&self, target: &str) -> String {
        let mut stream = TcpStream::connect(&self.address).unwrap();
        let host = &self.address;
        write!(stream, "GET {target} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    }

    fn rules(&self) -> Value {
        let answer = self.get("/api/rules");
        serde_json::from_str(answer.split_once("\r\n\r\n").unwrap().1).unwrap()
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn rule<'a>(rules: &'a Value, id: &str) -> &'a Value {
    let rules = rules["rules"].as_array().unwrap();
    rules.iter().find(|r| r["id"] == id).unwrap()
}

#[test]
fn serves_the_rules_with_relations_and_writes_nothing() {
    let library = Library::new("browser-rules");
    let before = library.requirements();
    let serving = Serving::start(&library.folder.join(".reqmd/fr"));

    let page = serving.get("/");
    assert!(page.starts_with("HTTP/1.1 200 OK\r\n"), "{page}");
    assert!(page.contains("script-src 'self'"), "{page}");
    let rules = serving.rules();
    assert_eq!(rules["rules"].as_array().unwrap().len(), 5);
    assert_eq!(rules["problems"], serde_json::json!([]));
    let extend = rule(&rules, "FR-LOAN-03");
    assert_eq!(extend["file"], ".reqmd/fr/FR-LOAN-03.md");
    assert_eq!(
        extend["links"],
        serde_json::json!([
            { "label": "exception", "id": "FR-LOAN-12" },
            { "label": "used by", "id": "FR-USER-01" },
        ])
    );
    let reserved = rule(&rules, "FR-LOAN-12")["html"].as_str().unwrap();
    assert!(
        reserved.contains("<strong>Given</strong> Ben"),
        "{reserved}"
    );
    assert_eq!(library.requirements(), before);
}

#[test]
fn shows_changes_and_problems_without_a_restart() {
    let library = Library::new("browser-changes");
    let serving = Serving::start(&library.folder);
    library.write("fr/notes.md", "no rule");
    library.write(
        "fr/FR-LOAN-03.md",
        "---\ntitle: New\nstate: active\nrelations:\n  uses: [FR-LOAN-99]\n---\nRule.\n",
    );
    let rules = serving.rules();
    assert_eq!(rule(&rules, "FR-LOAN-03")["title"], "New");
    let problems = rules["problems"].to_string();
    assert!(problems.contains("`notes` is not an ID"), "{problems}");
    assert!(problems.contains("names FR-LOAN-99"), "{problems}");

    library.write("config.yaml", "schema: v9\n");
    let broken = serving.get("/api/rules");
    assert!(broken.starts_with("HTTP/1.1 500"), "{broken}");
    assert!(broken.contains("schema `v9` is not supported"), "{broken}");
}

#[test]
fn a_busy_port_without_a_terminal_names_a_free_one_and_fails() {
    let library = Library::new("browser-port");
    let held = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = held.local_addr().unwrap().port();
    let result = Command::new(env!("CARGO_BIN_EXE_reqmd"))
        .args(["browser", "--port", &port.to_string()])
        .arg(&library.folder)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!result.status.success());
    let said = String::from_utf8(result.stderr).unwrap();
    assert!(
        said.contains(&format!("port {port} is in use")) && said.contains("reqmd browser --port "),
        "{said}"
    );
}

#[test]
fn does_not_start_outside_of_a_project() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("browser-nowhere");
    std::fs::create_dir_all(&folder).unwrap();
    let library = Library { folder };
    let run = library.run(&["browser"]);
    assert!(!run.success);
    assert!(run.stderr.contains("reqmd init"), "{}", run.stderr);
}

#[test]
fn ctrl_c_ends_it_without_a_complaint() {
    let mut serving = Serving::start(&Library::new("browser-end").folder);
    // SAFETY: signals the child started above, which is not waited for yet.
    unsafe { libc::kill(serving.child.id() as libc::pid_t, libc::SIGINT) };
    assert_eq!(serving.child.wait().unwrap().code(), Some(0));
}
