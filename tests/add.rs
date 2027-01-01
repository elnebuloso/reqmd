mod common;

use common::{Library, Run};

const ADD: [&str; 7] = [
    "add",
    "--prefix=FR-USER",
    "--title=Accounts are free",
    "--text=An account MUST cost nothing.",
    "--search-words=reader",
    "--judged=FR-USER-01: One account, and it is free",
    "--judged=FR-LOAN-12: The price says nothing about loans",
];
const LAST: &str = "--judged=FR-LOAN-03: The price says nothing about loans";

fn add(library: &Library, options: &[&str]) -> Run {
    library.run(&[&ADD, options].concat())
}

fn refused(library: &Library, args: &[&str], reason: &str) -> Run {
    let before = library.requirements();
    let run = library.run(args);
    assert!(!run.success, "{}", run.stdout);
    assert!(run.stderr.contains(reason), "{}", run.stderr);
    assert_eq!(library.requirements(), before);
    run
}

fn added(library: &Library, options: &[&str]) -> String {
    let run = add(library, options);
    assert!(run.success, "{}{}", run.stdout, run.stderr);
    assert!(library.run(&["check"]).success);
    library.read(".requirements/fr/FR-USER-02.md")
}

#[test]
fn a_rule_is_written_from_the_options() {
    let library = Library::new("add-plain");
    assert_eq!(
        added(&library, &[LAST]),
        "---\ntitle: Accounts are free\nstate: planned\n---\nAn account MUST cost nothing.\n"
    );
}

#[test]
fn state_and_exceptions_are_written_as_fields() {
    let library = Library::new("add-fields");
    let rule = added(
        &library,
        &[LAST, "--state=active", "--exception-to=FR-USER-01"],
    );
    assert!(
        rule.contains("state: active\nrelations:\n  exception_to: [FR-USER-01]\n---\n"),
        "{rule}"
    );
}

#[test]
fn a_title_that_yaml_would_change_is_put_in_quotes() {
    for (name, title, line) in [
        ("colon", "Desk: it's closed", "title: 'Desk: it''s closed'"),
        ("hash", "Desk #4 is closed", "title: 'Desk #4 is closed'"),
    ] {
        let library = Library::new(&format!("add-title-{name}"));
        let title = format!("--title={title}");
        let args = [&ADD[..2], &[title.as_str()], &ADD[3..], &[LAST]].concat();
        let run = library.run(&args);
        assert!(run.success, "{}{}", run.stdout, run.stderr);
        let rule = library.read(".requirements/fr/FR-USER-02.md");
        assert!(rule.contains(line), "{rule}");
        assert!(library.run(&["check"]).success);
    }
}

#[test]
fn nothing_is_written_until_the_closest_rules_are_judged_with_a_reason() {
    let library = Library::new("add-judged");
    for options in [
        &[][..],
        &["--judged=FR-LOAN-03: "],
        &["--judged=FR-LOAN-20: Another rule"],
    ] {
        let run = refused(&library, &[&ADD, options].concat(), "nothing written");
        assert_eq!(
            run.stdout,
            "FR-LOAN-03 (active) A reader can extend a loan before it is due.\n"
        );
    }
}

#[test]
fn a_rule_that_violates_the_format_is_refused() {
    let library = Library::new("add-invalid");
    for (option, reason) in [
        ("--state=retired", "`planned` or `active`"),
        ("--exception-to=FR-LOAN-99", "FR-LOAN-99"),
        ("--exception-to=FR-LOAN-05", "is `replaced`"),
        ("--judged=FR-LOAN-03", "FR-LOAN-12: <reason>"),
    ] {
        refused(&library, &[&ADD[..], &[LAST, option]].concat(), reason);
    }
    let empty = [&ADD[..3], &["--text= "], &ADD[4..], &[LAST]].concat();
    refused(&library, &empty, "the text of the rule is missing");
}
