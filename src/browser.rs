//! Serves the rules as a page for a person, as long as the command runs. Read-only: no request changes anything.

use std::borrow::Cow;
use std::fs;
use std::io::{self, BufRead, IsTerminal, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use clap::Args;
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use serde_json::{Value, json};

use crate::project::Project;
use crate::requirement::Requirement;
use crate::{Output, VERSION, check, links, references, report};

/// REQM on the keys of a telephone.
const PORT: u16 = 7376;
/// More than any browser sends for a page of this kind.
const LONGEST_HEAD: usize = 32 << 10;
const PATIENCE: Duration = Duration::from_secs(10);

#[derive(Args)]
pub struct BrowserArgs {
    /// Folder of the project or one in it [default: the current folder]
    path: Option<PathBuf>,
    /// Port to serve the page on. If it is in use, the next free one is offered; `0` takes any
    #[arg(long, default_value_t = PORT)]
    port: u16,
    /// Address to serve the page on. `0.0.0.0` lets everybody in the network read the rules, without a password
    #[arg(long, value_name = "ADDRESS", default_value = "127.0.0.1")]
    host: IpAddr,
}

/// Returns only if nothing was started.
pub fn run(args: &BrowserArgs, current: &Path) -> Result<Output, String> {
    let start = current.join(args.path.as_deref().unwrap_or(Path::new("")));
    let start = fs::canonicalize(&start).map_err(|e| format!("{}: {e}", start.display()))?;
    let folder = Project::load(&start)?.folder;
    let Some(listener) = listen(args)? else {
        return Ok(Output {
            text: "nothing started\n".to_string(),
            problems: Vec::new(),
        });
    };
    let address = listener.local_addr().map_err(|e| e.to_string())?;
    if !args.host.is_loopback() {
        report(
            "warning: everybody in the network can read the rules, there is no password and no encryption",
        );
    }
    end_on_interruption();
    let _ = writeln!(
        io::stdout(),
        "{} on http://{}, Ctrl-C ends it",
        folder.display(),
        reachable(address)
    );
    let site = Arc::new(Site {
        folder,
        local_only: args.host.is_loopback(),
    });
    // shortcut: a thread for every connection and no limit on them, add one if the page is ever meant for the internet.
    for stream in listener.incoming().flatten() {
        let site = Arc::clone(&site);
        // Without a thread to spare the connection is dropped, and the page asks again.
        let _ = thread::Builder::new().spawn(move || converse(stream, &site));
    }
    unreachable!("a listener never stops to wait for connections")
}

/// The address a browser on this machine opens: one cannot go to "every address".
fn reachable(mut address: SocketAddr) -> SocketAddr {
    if address.ip().is_unspecified() {
        address.set_ip(match address.ip() {
            IpAddr::V4(_) => Ipv4Addr::LOCALHOST.into(),
            IpAddr::V6(_) => Ipv6Addr::LOCALHOST.into(),
        });
    }
    address
}

/// Listens on the port asked for, or on the next free one if the user agrees to it, `None` if not.
fn listen(args: &BrowserArgs) -> Result<Option<TcpListener>, String> {
    let bind = |port| TcpListener::bind((args.host, port));
    match bind(args.port) {
        Ok(listener) => return Ok(Some(listener)),
        Err(e) if e.kind() == io::ErrorKind::AddrInUse => {}
        Err(e) => return Err(format!("{}:{}: {e}", args.host, args.port)),
    }
    // Held from here on, so nobody takes the port while the question stands.
    let free = (args.port..=u16::MAX)
        .skip(1)
        .find_map(|port| Some((bind(port).ok()?, port)));
    let Some((listener, port)) = free else {
        return Err(format!(
            "port {} is in use, and so is every one above it",
            args.port
        ));
    };
    if !io::stdin().is_terminal() {
        let mut command = format!("reqmd browser --port {port}");
        if args.host != Ipv4Addr::LOCALHOST {
            command += &format!(" --host {}", args.host);
        }
        if let Some(path) = &args.path {
            let path = path.display().to_string().replace('\'', r"'\''");
            command += &format!(" '{path}'");
        }
        return Err(format!(
            "port {} is in use, {port} is free: {command}",
            args.port
        ));
    }
    let question = format!("Port {} is in use. Use {port}? [Y/n] ", args.port);
    let yes = confirm(&mut io::stdin().lock(), &question).map_err(|e| format!("no answer: {e}"))?;
    Ok(yes.then_some(listener))
}

/// Asks until the answer is clear, no answer means yes.
fn confirm(answers: &mut impl BufRead, question: &str) -> io::Result<bool> {
    loop {
        let mut out = io::stdout();
        write!(out, "{question}")?;
        out.flush()?;
        let mut line = String::new();
        if answers.read_line(&mut line)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        match line.trim().to_lowercase().as_str() {
            "" | "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => {}
        }
    }
}

extern "C" fn leave(_: libc::c_int) {
    // SAFETY: `_exit` may be called in a signal handler, and nothing here is left half-written.
    unsafe { libc::_exit(0) }
}

/// Ctrl-C is how this command ends, not how it fails.
fn end_on_interruption() {
    let handler = leave as extern "C" fn(libc::c_int) as libc::sighandler_t;
    // SAFETY: the handler only calls `_exit`.
    unsafe {
        libc::signal(libc::SIGINT, handler);
        libc::signal(libc::SIGTERM, handler);
    }
}

struct Site {
    folder: PathBuf,
    /// Listening on loopback only, so every honest request names this machine as its host.
    local_only: bool,
}

struct Answer {
    status: &'static str,
    kind: &'static str,
    body: Cow<'static, [u8]>,
}

const JSON: &str = "application/json; charset=utf-8";
const FONT: &str = "font/woff2";

fn page(kind: &'static str, body: &'static [u8]) -> Answer {
    Answer {
        status: "200 OK",
        kind,
        body: body.into(),
    }
}

fn data(status: &'static str, value: &Value) -> Answer {
    Answer {
        status,
        kind: JSON,
        body: value.to_string().into_bytes().into(),
    }
}

fn refusal(status: &'static str, why: &str) -> Answer {
    data(status, &json!({ "error": why }))
}

/// One request and its answer. A connection that breaks or is too slow is simply over.
fn converse(mut stream: TcpStream, site: &Site) {
    let _ = stream.set_read_timeout(Some(PATIENCE));
    let _ = stream.set_write_timeout(Some(PATIENCE));
    let Some(head) = head(&mut stream) else {
        return;
    };
    let answer = site.answer(&head);
    let sent = format!(
        "HTTP/1.1 {}\r\n\
         Content-Type: {}\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\
         Cache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\n\
         Referrer-Policy: no-referrer\r\n\
         Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; \
         font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\n\r\n",
        answer.status,
        answer.kind,
        answer.body.len()
    );
    let _ = stream
        .write_all(sent.as_bytes())
        .and_then(|()| stream.write_all(&answer.body));
}

/// The request up to the empty line, `None` for one that is too long, too slow or cut off.
fn head(stream: &mut impl Read) -> Option<String> {
    let started = Instant::now();
    let mut head = Vec::new();
    let mut piece = [0; 2048];
    while !head.windows(4).any(|end| end == b"\r\n\r\n") {
        let read = stream.read(&mut piece).ok()?;
        if read == 0 || head.len() + read > LONGEST_HEAD || started.elapsed() > PATIENCE {
            return None;
        }
        head.extend_from_slice(&piece[..read]);
    }
    String::from_utf8(head).ok()
}

impl Site {
    fn answer(&self, head: &str) -> Answer {
        let mut lines = head.split("\r\n");
        let mut first = lines.next().unwrap_or_default().split(' ');
        let (Some(method), Some(target)) = (first.next(), first.next()) else {
            return refusal("400 Bad Request", "not a request");
        };
        let host = lines
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.eq_ignore_ascii_case("host"))
            .map(|(_, host)| host.trim());
        // A foreign page can point its own name at this machine and read the answers; its name is what gives it away.
        if self.local_only && !host.is_some_and(names_this_machine) {
            return refusal("403 Forbidden", "asked for under a name that is not local");
        }
        if method != "GET" {
            return refusal("405 Method Not Allowed", "only GET");
        }
        match target.split('?').next().unwrap_or_default() {
            "/" => page(
                "text/html; charset=utf-8",
                include_bytes!("browser/index.html"),
            ),
            "/style.css" => page(
                "text/css; charset=utf-8",
                include_bytes!("browser/style.css"),
            ),
            "/app.js" => page(
                "text/javascript; charset=utf-8",
                include_bytes!("browser/app.js"),
            ),
            "/theme.js" => page(
                "text/javascript; charset=utf-8",
                include_bytes!("browser/theme.js"),
            ),
            "/logo.svg" => page("image/svg+xml", include_bytes!("../logo.svg")),
            "/font/spline-sans.woff2" => {
                page(FONT, include_bytes!("browser/font/spline-sans.woff2"))
            }
            "/font/spline-sans-ext.woff2" => {
                page(FONT, include_bytes!("browser/font/spline-sans-ext.woff2"))
            }
            "/font/spline-sans-mono.woff2" => {
                page(FONT, include_bytes!("browser/font/spline-sans-mono.woff2"))
            }
            // The licence has to come along wherever the fonts go.
            "/font/OFL.txt" => page(
                "text/plain; charset=utf-8",
                include_bytes!("browser/font/OFL.txt"),
            ),
            "/api/rules" => match rules(&self.folder) {
                Ok(rules) => data("200 OK", &rules),
                Err(why) => refusal("500 Internal Server Error", &why),
            },
            _ => refusal("404 Not Found", "no such page"),
        }
    }
}

/// Everything the page shows, read anew.
fn rules(folder: &Path) -> Result<Value, String> {
    let mut project = Project::load(folder)?;
    let mut problems = std::mem::take(&mut project.unreadable);
    problems.append(&mut check::run(&project));
    problems.append(&mut references::run(&project));
    let rules: Vec<Value> = project
        .requirements
        .iter()
        .map(|r| rule(&project, r))
        .collect();
    let config = &project.config;
    Ok(json!({
        "version": VERSION,
        "path": folder.display().to_string(),
        "kinds": config.kinds,
        "domains": config.domains,
        "tags": config.tags,
        "rules": rules,
        "problems": problems,
    }))
}

fn rule(project: &Project, requirement: &Requirement) -> Value {
    let Requirement {
        id, header, text, ..
    } = requirement;
    let links: Vec<Value> = links(project, requirement)
        .into_iter()
        .map(|(label, id)| json!({ "label": label, "id": id.to_string() }))
        .collect();
    json!({
        "id": id.to_string(),
        "kind": id.kind(),
        "domain": id.domain(),
        "file": requirement.path,
        "state": header.state.to_string(),
        "title": header.title,
        "tags": header.tags,
        "rationale": header.rationale,
        "reason": header.reason,
        "summary": requirement.rule(),
        "text": text,
        "html": to_html(text),
        "links": links,
    })
}

/// HTML in the text is shown as it is written, never run.
fn to_html(text: &str) -> String {
    // The title of the rule is above it on the page.
    let lower = |level| match level {
        HeadingLevel::H1 | HeadingLevel::H2 => HeadingLevel::H3,
        other => other,
    };
    let events = Parser::new_ext(text, Options::ENABLE_TABLES).map(|event| match event {
        Event::Html(html) | Event::InlineHtml(html) => Event::Text(html),
        Event::Start(Tag::Heading {
            level,
            id,
            classes,
            attrs,
        }) => Event::Start(Tag::Heading {
            level: lower(level),
            id,
            classes,
            attrs,
        }),
        Event::End(TagEnd::Heading(level)) => Event::End(TagEnd::Heading(lower(level))),
        other => other,
    });
    let mut out = String::new();
    html::push_html(&mut out, events);
    out
}

/// Whether a `Host` header, with or without a port, is a name only this machine goes by.
fn names_this_machine(host: &str) -> bool {
    let (name, port) = match host.rsplit_once(':') {
        Some((name, port)) if !port.ends_with(']') => (name, port),
        _ => (host, "0"),
    };
    let name = name.trim_start_matches('[').trim_end_matches(']');
    port.parse::<u16>().is_ok()
        && (name.eq_ignore_ascii_case("localhost")
            || name.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(local_only: bool) -> Site {
        Site {
            folder: PathBuf::from("tests/search"),
            local_only,
        }
    }

    fn get(target: &str) -> Answer {
        site(true).answer(&format!(
            "GET {target} HTTP/1.1\r\nHost: localhost:7376\r\n\r\n"
        ))
    }

    #[test]
    fn only_names_of_this_machine_pass_as_host() {
        for host in [
            "localhost",
            "LOCALHOST:7376",
            "127.0.0.1:7376",
            "127.0.0.1",
            "[::1]:7376",
            "[::1]",
        ] {
            assert!(names_this_machine(host), "{host}");
        }
        for host in [
            "",
            "example.com",
            "example.com:7376",
            "localhost.example.com",
            "127.0.0.1.example.com:7376",
            "192.168.1.5:7376",
            "localhost:x",
        ] {
            assert!(!names_this_machine(host), "{host}");
        }
    }

    #[test]
    fn a_foreign_host_is_refused_unless_the_network_was_let_in() {
        let asked = "GET / HTTP/1.1\r\nhost: example.com\r\n\r\n";
        assert_eq!(site(true).answer(asked).status, "403 Forbidden");
        let nameless = site(true).answer("GET / HTTP/1.1\r\n\r\n");
        assert_eq!(nameless.status, "403 Forbidden");
        assert_eq!(site(false).answer(asked).status, "200 OK");
    }

    #[test]
    fn what_is_no_get_of_a_known_page_is_refused() {
        let site = site(false);
        assert_eq!(site.answer("\r\n\r\n").status, "400 Bad Request");
        let post = site.answer("POST /api/rules HTTP/1.1\r\n\r\n");
        assert_eq!(post.status, "405 Method Not Allowed");
        assert_eq!(get("/etc/passwd").status, "404 Not Found");
    }

    #[test]
    fn every_file_the_page_names_is_served_by_reqmd_itself() {
        let texts = ["/", "/style.css"].map(|target| get(target).body.into_owned());
        let texts = texts.map(|body| String::from_utf8(body).unwrap());
        let named: Vec<&str> = texts
            .iter()
            .flat_map(|text| text.split('"'))
            .filter(|part| part.starts_with('/') || part.contains("://"))
            .collect();
        assert!(named.len() >= 6, "{named:?}");
        for file in named {
            assert_eq!(get(file).status, "200 OK", "{file}");
        }
    }

    #[test]
    fn html_in_a_rule_is_shown_and_not_run() {
        let html =
            to_html("A <b>bold</b> rule.\n\n<script>alert(1)</script>\n\n## Scenario: <i>S</i>\n");
        assert!(!html.contains("<script") && !html.contains("<b>") && !html.contains("<i>"));
        assert!(html.contains("&lt;script&gt;alert(1)"), "{html}");
        assert!(html.contains("<h3>Scenario: "), "{html}");
    }

    #[test]
    fn a_request_cut_off_or_without_end_is_no_request() {
        let whole = "GET / HTTP/1.1\r\n\r\n";
        assert_eq!(head(&mut whole.as_bytes()).as_deref(), Some(whole));
        assert_eq!(head(&mut "GET / HTTP/1.1\r\n".as_bytes()), None);
        assert_eq!(head(&mut io::repeat(b'a')), None);
    }

    #[test]
    fn the_question_is_repeated_until_the_answer_is_clear() {
        let answer = |said: &str| confirm(&mut said.as_bytes(), "");
        assert!(answer("\n").unwrap());
        assert!(answer("what\nY\n").unwrap());
        assert!(!answer("no\n").unwrap());
        assert!(answer("").is_err());
    }

    #[test]
    fn every_address_is_opened_at_loopback() {
        let opened = |address: &str| reachable(address.parse().unwrap()).to_string();
        assert_eq!(opened("0.0.0.0:7376"), "127.0.0.1:7376");
        assert_eq!(opened("[::]:7376"), "[::1]:7376");
        assert_eq!(opened("192.168.1.5:7376"), "192.168.1.5:7376");
    }
}
