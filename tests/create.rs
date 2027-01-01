mod common;

use common::{Library, Run};

// The search words match no rule, unless a test says so.
const FIRST: [&str; 5] = [
    "create",
    "draft.md",
    "--prefix",
    "FR-LOAN",
    "--search-words=zebra",
];
const REVIEWED: [&str; 7] = [
    "create",
    "draft.md",
    "--prefix",
    "FR-LOAN",
    "--search-words=zebra",
    "--review",
    "list.yaml",
];

// Shares words with FR-USER-01 only and refers to FR-LOAN-03, so both have to be judged.
const FIELDS: &str = "title: Accounts are free\nstate: planned\nrelations:\n  uses: [FR-LOAN-03]";
const TEXT: &str = "Accounts are free.";

fn library(name: &str) -> Library {
    let library = Library::new(name);
    library.draft(FIELDS, TEXT);
    library
}

fn refused(library: &Library, args: &[&str], reasons: &[&str]) -> Run {
    let before = library.requirements();
    let run = library.run(args);
    assert!(!run.success, "{}", run.stdout);
    for reason in reasons {
        assert!(run.stderr.contains(reason), "{reason}: {}", run.stderr);
    }
    assert_eq!(library.requirements(), before);
    run
}

#[test]
fn the_first_run_shows_what_to_judge_and_writes_an_empty_list() {
    let library = library("create-first");
    let run = refused(&library, &FIRST, &["judge the 2 rule(s)"]);
    assert!(run.stdout.contains("A reader has one account."));
    let list = library.read("draft.review.yaml");
    assert!(
        list.ends_with(
            "
# FR-USER-01  A reader has one account
- id: FR-USER-01
  judgement:
  reason:

# FR-LOAN-03  A loan can be extended
- id: FR-LOAN-03
  judgement:
  reason:
"
        ),
        "{list}"
    );

    let unfilled = [&FIRST[..], &["--review", "draft.review.yaml"]].concat();
    refused(
        &library,
        &unfilled,
        &["FR-USER-01 is not judged", "FR-LOAN-03 is not judged"],
    );
    refused(&library, &FIRST, &["exists already"]);
    assert_eq!(library.read("draft.review.yaml"), list);
}

#[test]
fn a_judged_rule_is_written_unchanged_under_the_next_number() {
    let library = library("create-written");
    library.write(
        "fr/FR-LOAN-31.md",
        "---\ntitle: Dogs bark\nstate: retired\nreason: Gone\n---\nDogs bark.\n",
    );
    library.review(&[
        ("FR-USER-01", "unrelated", ""),
        (
            "FR-LOAN-03",
            "compatible",
            "Free or not, loans can be extended",
        ),
    ]);
    let run = library.run(&REVIEWED);
    assert!(run.success, "{}", run.stderr);
    assert!(run.stdout.contains("created FR-LOAN-32"), "{}", run.stdout);
    assert_eq!(
        library.read(".requirements/fr/FR-LOAN-32.md"),
        library.read("draft.md")
    );
    let check = library.run(&["check"]);
    assert!(check.success, "{}", check.stdout);
}

#[test]
fn judgements_that_forbid_the_rule_are_refused() {
    let library = library("create-judgements");
    for (judgement, reason, message) in [
        ("", "", "is not judged"),
        ("compatible", "", "needs a reason"),
        ("duplicate", "Same", "says the same already"),
        ("contradicts", "Both cannot hold", "let the user decide"),
        ("maybe", "Hm", "maybe"),
    ] {
        library.review(&[
            ("FR-USER-01", judgement, reason),
            ("FR-LOAN-03", "compatible", "Fits"),
        ]);
        refused(&library, &REVIEWED, &[message]);
    }
}

#[test]
fn a_rule_the_draft_refers_to_cannot_be_unrelated() {
    let library = library("create-linked");
    library.review(&[
        ("FR-USER-01", "unrelated", ""),
        ("FR-LOAN-03", "unrelated", ""),
    ]);
    let run = refused(&library, &REVIEWED, &["FR-LOAN-03 cannot be `unrelated`"]);
    assert!(!run.stderr.contains("FR-USER-01"), "{}", run.stderr);

    library.draft(
        "title: Accounts are free\nstate: planned",
        "Accounts are free, see FR-LOAN-03.",
    );
    refused(&library, &REVIEWED, &["FR-LOAN-03 cannot be `unrelated`"]);
}

#[test]
fn a_match_that_came_after_the_list_has_to_be_judged_too() {
    let library = library("create-new-match");
    library.review(&[
        ("FR-USER-01", "unrelated", ""),
        ("FR-LOAN-03", "compatible", "Fits"),
    ]);
    library.write(
        "fr/FR-USER-02.md",
        "---\ntitle: Accounts cost a fee\nstate: active\n---\nAccounts cost a fee.\n",
    );
    refused(&library, &REVIEWED, &["FR-USER-02 is missing"]);
}

#[test]
fn a_rule_without_any_match_is_written_at_once() {
    let library = library("create-no-match");
    library.draft("title: Dogs bark\nstate: active", "Dogs bark.");
    let run = library.run(&FIRST);
    assert!(run.success, "{}", run.stderr);
    assert!(run.stdout.contains("created FR-LOAN-21"), "{}", run.stdout);
}

#[test]
fn drafts_that_violate_the_format_are_refused_before_the_search() {
    let library = library("create-format");
    for (fields, text, message) in [
        (
            "title: T\nstate: retired\nreason: R",
            "Rule.",
            "not `retired`",
        ),
        (
            "title: T\nstate: retiring\nreason: R",
            "Rule.",
            "not `retiring`",
        ),
        ("title: T\nstate: active\ntags: [x]", "Rule.", "tag `x`"),
        ("title: T\nstate: active", "", "text of the rule is missing"),
        (
            "title: T\nstate: active\nrelations:\n  uses: [FR-LOAN-05]",
            "Rule.",
            "`replaced`",
        ),
        (
            "title: T\nstate: active\nreplaces: [FR-LOAN-03]",
            "Rule.",
            "reqmd replace",
        ),
    ] {
        library.draft(fields, text);
        let run = refused(&library, &FIRST, &[message, "draft.md"]);
        assert!(run.stdout.is_empty(), "{}", run.stdout);
    }
    assert!(!library.folder.join("draft.review.yaml").exists());

    library.draft(FIELDS, TEXT);
    let unknown = [
        "create",
        "draft.md",
        "--prefix",
        "FR-DOG",
        "--search-words=zebra",
    ];
    refused(&library, &unknown, &["domain `dog`"]);
}

#[test]
fn nothing_is_written_while_a_file_cannot_be_read() {
    let library = library("create-unreadable");
    library.write("fr/FR-LOAN-40.md", "no fields\n");
    refused(&library, &FIRST, &["FR-LOAN-40.md"]);
    assert!(!library.folder.join("draft.review.yaml").exists());
}

#[test]
fn a_rationale_is_taken_over_from_the_draft() {
    let library = Library::new("create-rationale");
    library.draft(
        "title: Zebras\nstate: active\nrationale: The law demands it",
        "Zebras.",
    );
    let run = library.run(&[
        "create",
        "draft.md",
        "--prefix",
        "FR-USER",
        "--search-words=law",
    ]);
    assert!(run.success, "{}", run.stderr);
    let created = library.read(".requirements/fr/FR-USER-02.md");
    assert!(
        created.contains("\nrationale: The law demands it\n"),
        "{created}"
    );
}

#[test]
fn search_words_are_needed_and_find_rules_but_do_not_get_into_the_new_one() {
    let library = Library::new("create-search-words");
    library.draft("title: Zebras\nstate: active", "Zebras.");
    let command = ["create", "draft.md", "--prefix", "FR-USER"];
    refused(&library, &command, &["--search-words"]);
    let empty = [&command[..], &["--search-words", " , "]].concat();
    refused(&library, &empty, &["at least one word"]);

    let words = [&command[..], &["--search-words", "animal, account"]].concat();
    refused(&library, &words, &["judge the 1 rule(s)"]);
    library.review(&[("FR-USER-01", "unrelated", "")]);
    let run = library.run(&[&words[..], &["--review", "list.yaml"]].concat());
    assert!(run.success, "{}", run.stderr);
    let created = library.read(".requirements/fr/FR-USER-02.md");
    assert_eq!(created, library.read("draft.md"));
}
