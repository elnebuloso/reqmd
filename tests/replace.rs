mod common;

use common::{Library, Run};

// Shares no word with any rule, so nothing has to be judged unless a test says so.
fn library(name: &str, state: &str, replaces: &str) -> Library {
    let library = Library::new(name);
    let fields = format!("title: Dogs bark\nstate: {state}\nreplaces: [{replaces}]");
    library.draft(&fields, "Dogs bark.");
    library
}

fn replace(library: &Library, options: &[&str]) -> Run {
    library.run(
        &[
            &[
                "replace",
                "draft.md",
                "--prefix",
                "FR-LOAN",
                "--search-words=zebra",
            ],
            options,
        ]
        .concat(),
    )
}

fn written(library: &Library, options: &[&str]) -> String {
    let run = replace(library, options);
    assert!(run.success, "{}", run.stderr);
    assert!(run.stdout.contains("created FR-LOAN-21"), "{}", run.stdout);
    run.stdout
}

fn refused(library: &Library, options: &[&str], reason: &str) {
    let before = library.requirements();
    let run = replace(library, options);
    assert!(!run.success, "{}", run.stdout);
    assert!(run.stderr.contains(reason), "{}", run.stderr);
    assert_eq!(library.requirements(), before);
}

#[test]
fn a_planned_rule_is_replaced_at_once_and_needs_a_reason() {
    let library = library("replace-planned", "planned", "FR-LOAN-20");
    refused(&library, &[], "--reason");
    refused(&library, &["--reason", " "], "--reason");
    written(&library, &["--reason", "It's too long"]);
    assert_eq!(
        library.read(".requirements/fr/FR-LOAN-20.md"),
        "---
title: A loan lasts four weeks
state: replaced
reason: 'It''s too long'
replaces: [FR-LOAN-05]
---
A loan lasts four weeks.
"
    );
    let check = library.run(&["check"]);
    assert!(check.success, "{}", check.stdout);
}

#[test]
fn an_active_rule_stays_until_its_successor_is_active() {
    let library = library("replace-active", "planned", "FR-LOAN-12");
    let before = library.read(".requirements/fr/FR-LOAN-12.md");
    let output = written(&library, &[]);
    assert!(output.contains("FR-LOAN-12 stays `active`"), "{output}");
    assert_eq!(library.read(".requirements/fr/FR-LOAN-12.md"), before);
    assert!(library.run(&["check"]).success);
}

#[test]
fn an_active_successor_replaces_at_once_and_names_the_rules_to_adapt() {
    let library = library("replace-by-active", "active", "FR-LOAN-03");
    refused(&library, &[], "--reason");
    let output = written(&library, &["--reason", "Dogs"]);
    for id in ["FR-LOAN-12", "FR-USER-01"] {
        let note = format!("{id} still refers to FR-LOAN-03");
        assert!(output.contains(&note), "{output}");
    }
}

#[test]
fn a_replaced_rule_can_get_another_successor() {
    let library = library("replace-split", "planned", "FR-LOAN-05");
    written(&library, &[]);
    assert!(library.run(&["check"]).success);
}

#[test]
fn rules_that_cannot_be_replaced_are_refused() {
    refused(
        &library("replace-unknown", "planned", "FR-LOAN-99"),
        &[],
        "FR-LOAN-99",
    );
    refused(&library("replace-none", "planned", ""), &[], "`replaces`");
    let library = library("replace-retired", "planned", "FR-LOAN-30");
    library.write(
        "fr/FR-LOAN-30.md",
        "---\ntitle: Cats purr\nstate: retired\nreason: Gone\n---\nCats purr.\n",
    );
    refused(&library, &[], "is `retired`");
}

#[test]
fn only_the_replaced_rules_do_not_have_to_be_judged() {
    let library = library("replace-judged", "planned", "FR-LOAN-03");
    library.draft(
        "title: Loans can be extended twice\nstate: planned\nreplaces: [FR-LOAN-03]",
        "A loan can be extended twice.",
    );
    refused(&library, &[], "nothing written yet");
    let list = library.read("draft.review.yaml");
    assert!(!list.contains("- id: FR-LOAN-03"), "{list}");
    assert!(list.contains("- id: FR-LOAN-12"), "{list}");
    refused(
        &library,
        &["--review", "draft.review.yaml"],
        "FR-LOAN-12 is not judged",
    );
}

#[test]
fn a_rule_that_will_be_dropped_has_to_be_active_again_first() {
    let library = library("replace-retiring", "planned", "FR-LOAN-30");
    library.write(
        "fr/FR-LOAN-30.md",
        "---\ntitle: Cats purr\nstate: retiring\nreason: Later\n---\nCats purr.\n",
    );
    refused(&library, &[], "`reqmd activate FR-LOAN-30`");
}
