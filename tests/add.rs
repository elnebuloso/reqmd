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

#[test]
fn scenarios_are_written_in_the_form_of_the_files() {
    let library = Library::new("add-scenario");
    let first = "--scenario=Two free accounts\nGiven Ben has an account\nAnd Anna has one\nWhen they look at the price\nThen it is 0";
    let second = "--scenario=Short\n\n  Given a\nWhen b\nThen c\n";
    let rule = added(&library, &[LAST, first, second]);
    assert!(
        rule.ends_with(
            "An account MUST cost nothing.

## Scenario: Two free accounts
- **Given** Ben has an account
- **And** Anna has one
- **When** they look at the price
- **Then** it is 0

## Scenario: Short
- **Given** a
- **When** b
- **Then** c
"
        ),
        "{rule}"
    );

    let library = Library::new("add-scenario-invalid");
    for (scenario, reason) in [
        ("No step", "has no `**Given**`"),
        ("T\nGiven a\nThen c", "`**Then**` is not allowed here"),
        ("T\nSomething", "only steps such as"),
    ] {
        let scenario = format!("--scenario={scenario}");
        refused(
            &library,
            &[&ADD[..], &[LAST, scenario.as_str()]].concat(),
            reason,
        );
    }
}

#[test]
fn a_successor_leaves_the_old_rule_until_it_is_active() {
    let library = Library::new("add-replaces");
    let options = ["--replaces=FR-USER-01", LAST];
    let run = add(&library, &options);
    assert!(run.success, "{}{}", run.stdout, run.stderr);
    assert!(
        run.stdout.contains("FR-USER-01 stays `active`"),
        "{}",
        run.stdout
    );
    let rule = library.read(".requirements/fr/FR-USER-02.md");
    assert!(
        rule.contains("state: planned\nreplaces: [FR-USER-01]\n---\n"),
        "{rule}"
    );

    let library = Library::new("add-replaces-active");
    let active = [&ADD[..], &options, &["--state=active"]].concat();
    refused(&library, &active, "--reason");
    let run = library.run(&[&active[..], &["--reason=Too strict"]].concat());
    assert!(run.success, "{}{}", run.stdout, run.stderr);
    let old = library.read(".requirements/fr/FR-USER-01.md");
    assert!(
        old.contains("state: replaced\nreason: 'Too strict'\n"),
        "{old}"
    );
}

#[test]
fn only_the_replaced_rules_do_not_have_to_be_judged() {
    let library = Library::new("add-replaces-judged");
    let args = [&ADD[..5], &["--replaces=FR-USER-01"]].concat();
    let run = refused(&library, &args, "nothing written");
    assert!(!run.stdout.contains("FR-USER-01"), "{}", run.stdout);
    assert!(run.stdout.contains("FR-LOAN-12"), "{}", run.stdout);
}

#[test]
fn a_rule_that_cannot_be_replaced_is_refused() {
    let library = Library::new("add-replaces-refused");
    library.write(
        "fr/FR-LOAN-30.md",
        "---\ntitle: T\nstate: retiring\nreason: R\n---\nCats purr.\n",
    );
    let args = [&ADD[..], &[LAST, "--replaces=FR-LOAN-30"]].concat();
    refused(&library, &args, "`reqmd activate FR-LOAN-30`");
}
