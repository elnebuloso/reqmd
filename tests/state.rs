mod common;

use common::Library;

fn changed(library: &Library, args: &[&str]) -> String {
    let run = library.run(args);
    assert!(run.success, "{}", run.stderr);
    run.stdout
}

fn refused(library: &Library, args: &[&str], reason: &str) {
    let before = library.requirements();
    let run = library.run(args);
    assert!(!run.success, "{}", run.stdout);
    assert!(run.stderr.contains(reason), "{}", run.stderr);
    assert_eq!(library.requirements(), before);
}

fn rule(library: &Library, id: &str, title: &str, fields: &str) {
    let content = format!("---\ntitle: {title}\n{fields}\n---\n{title}.\n");
    library.write(&format!("fr/{id}.md"), &content);
}

fn state(library: &Library, id: &str) -> String {
    let file = library.read(&format!(".requirements/fr/{id}.md"));
    let line = file.lines().find(|line| line.starts_with("state:"));
    line.unwrap()["state: ".len()..].to_string()
}

/// FR-USER-01 is split into two rules that are both planned.
fn split(name: &str) -> Library {
    let library = Library::new(name);
    let fields = "state: planned\nreplaces: [FR-USER-01]";
    rule(&library, "FR-USER-02", "Adults have an account", fields);
    rule(&library, "FR-USER-03", "Children have none", fields);
    library
}

fn assert_check_is_clean(library: &Library) {
    let run = library.run(&["check"]);
    assert!(run.success, "{}", run.stdout);
}

#[test]
fn a_planned_rule_is_activated_or_discarded() {
    let library = Library::new("state-planned");
    changed(&library, &["activate", "FR-LOAN-20"]);
    assert_eq!(state(&library, "FR-LOAN-20"), "active");
    assert_check_is_clean(&library);

    let library = Library::new("state-discarded");
    changed(&library, &["discard", "FR-LOAN-20", "--reason", "Too long"]);
    assert!(
        library
            .read(".requirements/fr/FR-LOAN-20.md")
            .contains("state: discarded\nreason: 'Too long'\n")
    );
    assert_check_is_clean(&library);
}

#[test]
fn a_retired_rule_names_the_rules_in_force_that_still_refer_to_it() {
    let library = Library::new("state-retired");
    rule(
        &library,
        "FR-USER-04",
        "Dogs bark",
        "state: retired\nreason: Gone\nrelations:\n  uses: [FR-LOAN-03]",
    );
    rule(
        &library,
        "FR-USER-05",
        "Cats obey FR-LOAN-03",
        "state: active",
    );
    let output = changed(&library, &["retire", "FR-LOAN-03", "--reason", "Unused"]);
    assert!(
        library
            .read(".requirements/fr/FR-LOAN-03.md")
            .contains("state: retired\nreason: 'Unused'\n")
    );
    for id in ["FR-LOAN-12", "FR-USER-01", "FR-USER-05"] {
        assert!(output.contains(&format!("{id} still refers to FR-LOAN-03")));
    }
    assert!(!output.contains("FR-USER-04"), "{output}");
}

#[test]
fn other_states_are_refused() {
    let library = Library::new("state-other");
    let reason = ["--reason", "R"];
    for (command, id, message) in [
        ("activate", "FR-LOAN-03", "is `active`"),
        ("activate", "FR-LOAN-05", "is `replaced`"),
        ("discard", "FR-LOAN-03", "is `active`"),
        ("discard", "FR-LOAN-05", "is `replaced`"),
        ("retire", "FR-LOAN-20", "is `planned`"),
        ("retire", "FR-LOAN-05", "is `replaced`"),
        ("retire", "FR-LOAN-99", "FR-LOAN-99 not found"),
    ] {
        refused(&library, &[&[command, id], &reason[..]].concat(), message);
    }
}

#[test]
fn a_reason_is_needed() {
    let library = Library::new("state-reason");
    for (command, id) in [("retire", "FR-LOAN-03"), ("discard", "FR-LOAN-20")] {
        refused(&library, &[command, id], "--reason");
        refused(&library, &[command, id, "--reason", " "], "--reason");
    }
}

#[test]
fn the_last_activated_successor_replaces_the_old_rule() {
    let library = split("state-split");
    let output = changed(&library, &["activate", "FR-USER-02"]);
    assert!(output.contains("FR-USER-01 stays `active`"), "{output}");
    assert_eq!(state(&library, "FR-USER-01"), "active");
    assert_check_is_clean(&library);

    let last = ["activate", "FR-USER-03"];
    refused(&library, &last, "FR-USER-01 becomes `replaced`");
    changed(&library, &[&last[..], &["--reason", "Split"]].concat());
    assert_eq!(state(&library, "FR-USER-03"), "active");
    assert!(
        library
            .read(".requirements/fr/FR-USER-01.md")
            .contains("state: replaced\nreason: 'Split'\n")
    );
    assert_check_is_clean(&library);
}

#[test]
fn discarding_the_last_missing_successor_replaces_the_old_rule() {
    let library = split("state-discard-last");
    changed(&library, &["activate", "FR-USER-02"]);
    let discard = ["discard", "FR-USER-03", "--reason", "Too strict"];
    refused(&library, &discard, "--replaced-reason");
    changed(
        &library,
        &[&discard[..], &["--replaced-reason", "Only adults"]].concat(),
    );
    assert_eq!(state(&library, "FR-USER-03"), "discarded");
    assert!(
        library
            .read(".requirements/fr/FR-USER-01.md")
            .contains("reason: 'Only adults'\n")
    );
    assert_check_is_clean(&library);
}

#[test]
fn an_old_rule_without_any_successor_left_is_named_and_stays_as_it_is() {
    let library = split("state-discard-all");
    changed(&library, &["discard", "FR-USER-02", "--reason", "No"]);
    let output = changed(&library, &["discard", "FR-USER-03", "--reason", "No"]);
    let note = "FR-USER-01 is `active`, but no rule takes its place";
    assert!(output.contains(note), "{output}");
    assert_eq!(state(&library, "FR-USER-01"), "active");

    let output = changed(&library, &["discard", "FR-LOAN-20", "--reason", "No"]);
    let note = "FR-LOAN-05 is `replaced`, but no rule takes its place";
    assert!(output.contains(note), "{output}");
    assert_check_is_clean(&library);
}

#[test]
fn a_rule_with_a_successor_cannot_be_retired() {
    let library = split("state-retire-successor");
    refused(
        &library,
        &["retire", "FR-USER-01", "--reason", "R"],
        "has to be `replaced`",
    );
}

#[test]
fn nothing_changes_while_the_project_is_ambiguous() {
    let library = Library::new("state-ambiguous");
    rule(&library, "FR-LOAN-020", "Dogs bark", "state: planned");
    refused(&library, &["activate", "FR-LOAN-20"], "several files");
    library.write("fr/FR-LOAN-40.md", "no fields\n");
    refused(&library, &["activate", "FR-LOAN-20"], "FR-LOAN-40.md");
}
