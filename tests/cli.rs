use std::fs;
use std::path::PathBuf;
use std::process::Command;

const CONFIG: &str = "schema: v1
kinds:
  fr: What the system does
domains:
  loan: Borrowing, extending and returning books
  user: Readers and their accounts
tags:
  fair-access: Every reader gets a fair chance to borrow a book
";

const EXTEND: &str = "---
title: A loan can be extended
state: active
---
A reader can extend a loan before it is due.
";

const RESERVED: &str = "---
title: A reserved book cannot be extended
state: active
tags: [fair-access]
relations:
  exception_to: [FR-LOAN-03]
---
A reader MUST NOT extend a loan while someone else has reserved the book.

## Scenario: Reserved by another reader
- **Given** Ben has borrowed a book that Anna has reserved
- **When** Ben extends his loan
- **Then** it is refused
";

const TWO_WEEKS: &str = "---
title: A loan lasts two weeks
state: replaced
reason: Readers asked for more time
---
A loan lasts two weeks.
";

const FOUR_WEEKS: &str = "---
title: A loan lasts four weeks
state: planned
replaces: [FR-LOAN-05]
---
A loan lasts four weeks.
";

const ACCOUNT: &str = "---
title: A reader has one account
state: active
tags: [fair-access]
relations:
  uses: [FR-LOAN-03]
---
A reader has one account.
";

struct Library {
    folder: PathBuf,
}

struct Run {
    stdout: String,
    stderr: String,
    success: bool,
}

impl Library {
    fn new(name: &str) -> Self {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join(".requirements/fr")).unwrap();
        let library = Library { folder };
        library.write("config.yaml", CONFIG);
        library.write("fr/FR-LOAN-03.md", EXTEND);
        library.write("fr/FR-LOAN-05.md", TWO_WEEKS);
        library.write("fr/FR-LOAN-12.md", RESERVED);
        library.write("fr/FR-LOAN-20.md", FOUR_WEEKS);
        library.write("fr/FR-USER-01.md", ACCOUNT);
        library
    }

    fn write(&self, path: &str, content: &str) {
        fs::write(self.folder.join(".requirements").join(path), content).unwrap();
    }

    fn run(&self, args: &[&str]) -> Run {
        self.run_in("", args)
    }

    fn run_in(&self, subfolder: &str, args: &[&str]) -> Run {
        let output = Command::new(env!("CARGO_BIN_EXE_reqmd"))
            .args(args)
            .current_dir(self.folder.join(subfolder))
            .output()
            .unwrap();
        Run {
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
            success: output.status.success(),
        }
    }
}

#[test]
fn list_shows_rules_that_hold_or_are_planned_and_counts_the_others() {
    let run = Library::new("list").run(&["list"]);
    assert_eq!(
        run.stdout,
        "FR-LOAN-03  active   A loan can be extended
FR-LOAN-12  active   A reserved book cannot be extended
FR-LOAN-20  planned  A loan lasts four weeks
FR-USER-01  active   A reader has one account
"
    );
    assert!(run.stderr.contains("left out 1 "), "{}", run.stderr);
    assert!(run.success);
}

#[test]
fn list_filters_by_domain_state_and_tag() {
    let library = Library::new("filters");
    let ids = |args: &[&str]| -> Vec<String> {
        let run = library.run(&[&["list"], args].concat());
        assert!(run.success, "{}", run.stderr);
        let first_word = |line: &str| line.split(' ').next().unwrap().to_string();
        run.stdout.lines().map(first_word).collect()
    };
    assert_eq!(ids(&["--domain", "user"]), ["FR-USER-01"]);
    assert_eq!(ids(&["--state", "replaced"]), ["FR-LOAN-05"]);
    assert_eq!(ids(&["--tag", "fair-access"]), ["FR-LOAN-12", "FR-USER-01"]);
    assert_eq!(
        ids(&["--tag", "fair-access", "--domain", "loan"]),
        ["FR-LOAN-12"]
    );
}

#[test]
fn list_refuses_unknown_domains_and_tags() {
    let library = Library::new("unknown-filter");
    let run = library.run(&["list", "--domain", "lona"]);
    assert!(!run.success);
    assert!(run.stderr.contains("lona") && run.stderr.contains("loan, user"));
    assert!(!library.run(&["list", "--tag", "fair"]).success);
}

#[test]
fn list_full_prints_a_whole_domain_with_scenarios() {
    let run = Library::new("full").run(&["list", "--full", "--domain", "loan"]);
    assert!(
        run.stdout
            .contains("A reader can extend a loan before it is due.\n---\nFR-LOAN-12  A reserved")
    );
    assert!(run.stdout.contains("- **Then** it is refused\n"));
    assert!(
        !run.stdout
            .contains("FR-USER-01  A reader has one account\nstate")
    );
}

#[test]
fn show_prints_relations_from_both_sides() {
    let library = Library::new("show");
    assert_eq!(
        library.run(&["show", "FR-LOAN-3"]).stdout,
        "FR-LOAN-03  A loan can be extended
state: active
exception: FR-LOAN-12  A reserved book cannot be extended
used by: FR-USER-01  A reader has one account

A reader can extend a loan before it is due.
"
    );
    let exception = library.run(&["show", "FR-LOAN-12"]).stdout;
    assert!(exception.contains("\nexception to: FR-LOAN-03  A loan can be extended\n"));
    let old = library.run(&["show", "FR-LOAN-05"]).stdout;
    assert!(old.contains("\nreason: Readers asked for more time\n"));
    assert!(old.contains("\nreplaced by: FR-LOAN-20  A loan lasts four weeks (planned)\n"));
}

#[test]
fn show_prints_several_rules_and_reports_missing_ones() {
    let run = Library::new("several").run(&["show", "FR-LOAN-20", "FR-LOAN-99", "FR-LOAN-03"]);
    assert!(run.stdout.starts_with("FR-LOAN-20  "));
    assert!(run.stdout.contains("\n---\nFR-LOAN-03  "));
    assert!(run.stderr.contains("FR-LOAN-99 not found"));
    assert!(!run.success);
}

#[test]
fn unreadable_files_are_reported_and_the_others_still_shown() {
    let library = Library::new("unreadable");
    library.write(
        "fr/FR-LOAN-04.md",
        "---\ntitle: T\nstate: done\n---\nRule.\n",
    );
    library.write("fr/notes.md", "Some notes");
    let run = library.run(&["list"]);
    assert_eq!(run.stdout.lines().count(), 4);
    assert!(run.stderr.contains(".requirements/fr/FR-LOAN-04.md: "));
    assert!(run.stderr.contains("line 3"), "{}", run.stderr);
    assert!(
        run.stderr
            .contains(".requirements/fr/notes.md: `notes` is not an ID")
    );
    assert!(!run.success);
}

#[test]
fn works_from_a_subfolder() {
    let library = Library::new("subfolder");
    fs::create_dir_all(library.folder.join("src/deep")).unwrap();
    let run = library.run_in("src/deep", &["list"]);
    assert_eq!(run.stdout.lines().count(), 4);
}

#[test]
fn an_unknown_schema_is_refused() {
    let library = Library::new("schema");
    library.write("config.yaml", "schema: v2\ndomains: other\n");
    let run = library.run(&["list"]);
    assert!(
        run.stderr.contains("schema `v2` is not supported"),
        "{}",
        run.stderr
    );
    assert!(run.stdout.is_empty() && !run.success);
}

#[test]
fn a_closed_output_is_no_error() {
    let library = Library::new("closed-output");
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let status = Command::new(env!("CARGO_BIN_EXE_reqmd"))
        .arg("list")
        .current_dir(&library.folder)
        .stdout(writer.try_clone().unwrap())
        .stderr(writer)
        .status()
        .unwrap();
    assert!(status.success(), "{status}");
}
