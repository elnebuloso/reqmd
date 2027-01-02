mod common;

use std::fs;

use common::{Library, Run};

/// The IDs of the matches and of the neighbours.
fn ids(run: &Run) -> (Vec<&str>, Vec<&str>) {
    let (matches, neighbours) = run.stdout.split_once("=== Direct neighbours").unwrap();
    let first_words = |part| {
        str::lines(part)
            .filter(|line| line.starts_with("FR-"))
            .map(|line| line.split(' ').next().unwrap())
            .collect()
    };
    (first_words(matches), first_words(neighbours))
}

fn rule(title: &str, fields: &str) -> String {
    format!("---\ntitle: {title}\nstate: active\n{fields}---\n{title}.\n")
}

#[test]
fn an_existing_rule_finds_others_in_force_but_not_itself() {
    let library = Library::new("related-id");
    let run = library.run(&["related", "FR-LOAN-12"]);
    assert!(run.success, "{}", run.stderr);
    let (matches, _) = ids(&run);
    assert_eq!(matches[0], "FR-LOAN-03");
    assert!(!matches.contains(&"FR-LOAN-12"));
    assert!(!matches.contains(&"FR-LOAN-05"));
    assert!(
        run.stdout
            .contains("A reader can extend a loan before it is due.")
    );

    let by_path = library.run(&["related", ".requirements/fr/FR-LOAN-12.md"]);
    assert_eq!(by_path.stdout, run.stdout);
}

#[test]
fn a_draft_with_any_file_name_is_searched_for() {
    let library = Library::new("related-draft");
    fs::write(
        library.folder.join("draft.md"),
        rule("Accounts are free", ""),
    )
    .unwrap();
    let run = library.run(&["related", "draft.md"]);
    assert!(run.success, "{}", run.stderr);
    assert_eq!(ids(&run).0, ["FR-USER-01"]);
}

#[test]
fn neighbours_are_shown_from_both_sides_unless_they_match_or_no_longer_hold() {
    let library = Library::new("related-neighbours");
    library.write(
        "fr/FR-USER-02.md",
        &rule(
            "Shelves close early",
            "relations:\n  uses: [FR-USER-03, FR-USER-05]\n",
        ),
    );
    library.write("fr/FR-USER-03.md", &rule("Night means darkness", ""));
    library.write(
        "fr/FR-USER-04.md",
        &rule(
            "Guards whistle",
            "relations:\n  exception_to: [FR-USER-02]\n",
        ),
    );
    library.write("fr/FR-USER-05.md", &rule("Shelves have numbers", ""));
    library.write(
        "fr/FR-USER-06.md",
        "---\ntitle: Dogs bark\nstate: retired\nreason: Gone\nrelations:\n  uses: [FR-USER-02]\n---\nDogs bark.\n",
    );
    let run = library.run(&["related", "FR-USER-02"]);
    assert_eq!(
        ids(&run),
        (vec!["FR-USER-05"], vec!["FR-USER-03", "FR-USER-04"])
    );
}

#[test]
fn a_rule_named_in_the_text_is_a_neighbour_from_both_sides() {
    let library = Library::new("related-text");
    let content = "---\ntitle: Dogs bark\nstate: active\n---\nDogs bark, see FR-USER-03.\n";
    library.write("fr/FR-USER-02.md", content);
    fs::write(library.folder.join("draft.md"), content).unwrap();
    library.write("fr/FR-USER-03.md", &rule("Night means darkness", ""));
    for (argument, neighbour) in [
        ("FR-USER-02", "FR-USER-03"),
        ("FR-USER-03", "FR-USER-02"),
        ("draft.md", "FR-USER-03"),
    ] {
        let run = library.run(&["related", argument]);
        assert_eq!(ids(&run).1, [neighbour], "{argument}");
    }
}

#[test]
fn a_link_of_a_draft_to_an_unknown_rule_is_reported() {
    let library = Library::new("related-unknown-link");
    let draft = rule(
        "Dogs bark",
        "relations:\n  uses: [FR-USER-01, FR-USER-99]\n",
    );
    fs::write(library.folder.join("draft.md"), draft).unwrap();
    let run = library.run(&["related", "draft.md"]);
    assert!(!run.success);
    assert!(
        run.stderr.contains("FR-USER-99 not found"),
        "{}",
        run.stderr
    );
    assert_eq!(ids(&run).1, ["FR-USER-01"]);
}

#[test]
fn at_most_20_matches_are_shown_in_full() {
    let library = Library::new("related-limit");
    for number in 10..45 {
        library.write(&format!("fr/FR-USER-{number}.md"), &rule("Dogs bark", ""));
    }
    let run = library.run(&["related", "FR-USER-10"]);
    let (matches, _) = ids(&run);
    assert_eq!(matches.len(), 20);
    assert_eq!((matches[0], matches[19]), ("FR-USER-11", "FR-USER-30"));
}

#[test]
fn the_short_list_has_30_matches_and_20_more_of_the_domain_of_the_best() {
    let library = Library::new("related-short-limit");
    for number in 10..50 {
        library.write(&format!("fr/FR-USER-{number}.md"), &rule("Dogs bark", ""));
        library.write(
            &format!("fr/FR-LOAN-{number}.md"),
            &rule("Cats and dogs", ""),
        );
    }
    library.write("fr/FR-USER-60.md", &rule("Dogs bark at night", ""));
    let run = library.run(&["related", "--text", "Dogs", "--search-words", "cats night"]);
    let (lines, _) = run.stdout.split_once("\n\n").unwrap();
    let ids: Vec<&str> = lines
        .lines()
        .map(|l| l.split(' ').next().unwrap())
        .collect();
    assert_eq!(ids[0], "FR-USER-60");
    let (closest, more) = ids.split_at(30);
    assert!(
        closest[1..].iter().all(|id| id.starts_with("FR-LOAN-")),
        "{lines}"
    );
    assert_eq!(more.len(), 20, "{lines}");
    assert!(more.iter().all(|id| id.starts_with("FR-USER-")), "{lines}");
    assert!(!more.contains(&"FR-USER-60"), "{lines}");
}

#[test]
fn unknown_ids_and_unreadable_files_are_refused() {
    let library = Library::new("related-refused");
    fs::write(library.folder.join("draft.md"), "Dogs bark.\n").unwrap();
    for (argument, reason) in [
        ("FR-LOAN-99", "FR-LOAN-99 not found"),
        ("missing.md", "neither an ID nor a file"),
        ("draft.md", "draft.md: the file has to start"),
    ] {
        let run = library.run(&["related", argument]);
        assert!(!run.success);
        assert!(run.stderr.contains(reason), "{}", run.stderr);
    }
}

#[test]
fn a_rationale_is_shown_but_does_not_count_as_a_match() {
    let library = Library::new("related-rationale");
    library.write(
        "fr/FR-USER-07.md",
        "---\ntitle: Shelves are blue\nstate: active\nrationale: Zebras\n---\nPaint shelves.\n",
    );
    library.draft("title: Zebras\nstate: active", "Zebras.");
    let run = library.run(&["related", "draft.md"]);
    assert!(run.stdout.contains("best first: 0 "), "{}", run.stdout);
    library.draft("title: Shelves\nstate: active", "Shelves.");
    let run = library.run(&["related", "draft.md"]);
    assert!(
        run.stdout.contains("\nrationale: Zebras\n"),
        "{}",
        run.stdout
    );
}

#[test]
fn search_words_find_rules_that_use_other_words() {
    let library = Library::new("related-search-words");
    library.draft("title: Zebras\nstate: active", "Zebras.");
    let run = library.run(&["related", "draft.md", "--search-words", "animal, account"]);
    assert!(run.stdout.contains("best first: 1 "), "{}", run.stdout);
    assert!(run.stdout.contains("FR-USER-01  "), "{}", run.stdout);
}

#[test]
fn a_rule_given_as_text_prints_one_line_per_related_rule() {
    let library = Library::new("related-as-text");
    library.write(
        "fr/FR-USER-07.md",
        "---\ntitle: T\nstate: planned\n---\nZebras graze\non the lawn.\n\n## Scenario: S\n- **Given** a\n- **When** b\n- **Then** c\n",
    );
    let text = ["related", "--text", "Zebras sleep, unlike FR-USER-01."];
    let run = library.run(&text);
    let (rules, next_step) = run.stdout.split_once("\n\n").unwrap();
    assert_eq!(
        rules,
        "FR-USER-07 (planned) Zebras graze on the lawn.\nFR-USER-01 (active) A reader has one account."
    );
    assert!(next_step.contains("reqmd add"), "{next_step}");
    assert!(
        next_step.contains("user (Readers and their accounts)"),
        "{next_step}"
    );
    let run = library.run(&["related", "--text", "Dogs", "--search-words", "graze"]);
    assert!(run.stdout.starts_with("FR-USER-07 "), "{}", run.stdout);
    let run = library.run(&["related", "--text", "Dogs"]);
    assert!(run.stdout.starts_with("no related rules\n\n"));
}

#[test]
fn a_rule_is_given_either_by_name_or_as_text() {
    let library = Library::new("related-either");
    assert!(!library.run(&["related"]).success);
    let both = ["related", "FR-LOAN-03", "--text", "Zebras"];
    assert!(!library.run(&both).success);
}
