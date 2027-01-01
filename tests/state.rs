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

fn reason_lines(library: &Library, id: &str) -> Vec<String> {
    let file = library.read(&format!(".requirements/fr/{id}.md"));
    file.lines()
        .filter(|line| line.starts_with("reason:"))
        .map(str::to_string)
        .collect()
}

/// FR-LOAN-03 will be dropped, FR-LOAN-12 and FR-USER-01 refer to it.
fn retiring(name: &str) -> Library {
    let library = Library::new(name);
    changed(
        &library,
        &["retire", "FR-LOAN-03", "--later", "--reason", "Next year"],
    );
    library
}

#[test]
fn a_rule_that_will_be_dropped_holds_until_then() {
    let library = retiring("state-retiring");
    assert_eq!(state(&library, "FR-LOAN-03"), "retiring");
    assert_check_is_clean(&library);
    for args in [&["list"][..], &["list", "--state", "retiring"]] {
        let list = changed(&library, args);
        assert!(
            list.contains("FR-LOAN-03  retiring  A loan can be extended"),
            "{list}"
        );
    }
    let shown = changed(&library, &["show", "FR-LOAN-03"]);
    assert!(
        shown.contains("state: retiring\nreason: Next year\n"),
        "{shown}"
    );
    let related = changed(&library, &["related", "FR-LOAN-12"]);
    assert!(related.contains("FR-LOAN-03  A loan can be extended"));
}

#[test]
fn a_rule_that_will_be_dropped_is_retired_with_the_old_or_a_new_reason() {
    for (name, options, reason) in [
        ("old", &[][..], "reason: 'Next year'"),
        ("new", &["--reason", "Now"], "reason: 'Now'"),
    ] {
        let library = retiring(&format!("state-retiring-{name}"));
        let output = changed(&library, &[&["retire", "FR-LOAN-03"], options].concat());
        assert!(output.contains("FR-USER-01 still refers to FR-LOAN-03"));
        assert_eq!(state(&library, "FR-LOAN-03"), "retired");
        assert_eq!(reason_lines(&library, "FR-LOAN-03"), [reason]);
    }
    let library = retiring("state-retiring-empty");
    refused(
        &library,
        &["retire", "FR-LOAN-03", "--reason", " "],
        "--reason",
    );
}

#[test]
fn a_rule_that_will_be_dropped_can_be_kept_after_all() {
    let library = Library::new("state-retiring-back");
    let before = library.requirements();
    changed(
        &library,
        &["retire", "FR-LOAN-03", "--later", "--reason", "Next year"],
    );
    changed(&library, &["activate", "FR-LOAN-03"]);
    assert_eq!(library.requirements(), before);
}

#[test]
fn only_an_active_rule_without_a_successor_can_be_dropped_later() {
    let library = split("state-later-refused");
    let later = ["--later", "--reason", "R"];
    for (id, message) in [
        ("FR-USER-01", "FR-USER-02 names it in `replaces`"),
        ("FR-LOAN-20", "is `planned`"),
        ("FR-LOAN-05", "is `replaced`"),
    ] {
        refused(&library, &[&["retire", id], &later[..]].concat(), message);
    }
    refused(&library, &["retire", "FR-LOAN-03", "--later"], "--reason");
}

#[test]
fn a_successor_of_a_rule_that_will_be_dropped_does_not_replace_it_too_early() {
    let library = split("state-retiring-split");
    // Two merged branches can lead here, no command does.
    rule(
        &library,
        "FR-USER-01",
        "Readers have one account",
        "state: retiring\nreason: R",
    );
    let output = changed(&library, &["activate", "FR-USER-02"]);
    assert!(output.contains("FR-USER-01 stays `retiring`"), "{output}");
    assert_eq!(state(&library, "FR-USER-01"), "retiring");
}

#[test]
fn retiring_names_the_titles_and_the_configuration_that_refer_to_the_rule() {
    let library = Library::new("state-names");
    let config = library.read(".requirements/config.yaml");
    library.write(
        "config.yaml",
        &config.replace("returning books", "returning books, see FR-LOAN-08"),
    );
    library.write(
        "fr/FR-LOAN-07.md",
        "---\ntitle: As in FR-LOAN-08\nstate: active\n---\nRule.\n",
    );
    library.write(
        "fr/FR-LOAN-08.md",
        "---\ntitle: T\nstate: active\n---\nRule.\n",
    );
    let run = library.run(&["retire", "FR-LOAN-08", "--reason", "R"]);
    let output = run.stdout + &run.stderr;
    assert!(run.success, "{output}");
    for place in ["FR-LOAN-07", "config.yaml"] {
        let note = format!("{place} still refers to FR-LOAN-08");
        assert!(output.contains(&note), "{output}");
    }
}

#[test]
fn a_rationale_stays_when_the_rule_ends_and_others_that_name_the_rule_are_listed() {
    let library = Library::new("state-rationale");
    let rule = |rationale: &str| {
        format!("---\ntitle: T\nstate: active\nrationale: {rationale}\n---\nRule.\n")
    };
    library.write("fr/FR-LOAN-07.md", &rule("The law demands it"));
    library.write("fr/FR-LOAN-08.md", &rule("Follows from FR-LOAN-07"));
    let output = changed(&library, &["retire", "FR-LOAN-07", "--reason", "New law"]);
    assert!(output.contains("FR-LOAN-08 still refers to FR-LOAN-07"));
    let shown = library.run(&["show", "FR-LOAN-07"]).stdout;
    assert!(
        shown.contains("state: retired\nrationale: The law demands it\nreason: New law\n"),
        "{shown}"
    );
}
