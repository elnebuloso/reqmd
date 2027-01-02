mod common;

use std::fs;

use common::Library;

const RULE: &str = "---\ntitle: T\nstate: active\n---\nRule.\n";

fn rule(fields: &str) -> String {
    format!("---\ntitle: T\n{fields}\n---\nRule.\n")
}

fn scenario(steps: &str) -> String {
    format!("{RULE}\n## Scenario: S\n{steps}\n")
}

fn config(old: &str, new: &str) -> String {
    let config =
        "schema: v1\nkinds:\n  fr: F\ndomains:\n  loan: L\n  user: U\ntags:\n  fair-access: A\n";
    assert!(config.contains(old));
    config.replace(old, new)
}

/// Writes one file into a valid library and expects exactly one problem.
fn assert_problem(name: &str, path: &str, content: &str, expected: &str) {
    let library = Library::new(&format!("check-{name}"));
    fs::create_dir_all(library.folder.join(".reqmd").join(path).parent().unwrap()).unwrap();
    library.write(path, content);
    let run = library.run(&["check"]);
    assert!(!run.success, "{name}");
    let output = run.stdout + &run.stderr;
    let problems: Vec<&str> = output.lines().filter(|l| l.contains(".reqmd/")).collect();
    assert_eq!(problems.len(), 1, "{name}: {output}");
    assert!(problems[0].contains(expected), "{name}: {output}");
    assert!(problems[0].contains(path), "{name}: {output}");
}

#[test]
fn a_valid_library_has_no_problems() {
    let library = Library::new("check-valid");
    library.write(
        "fr/FR-LOAN-06.md",
        &rule("state: retired\nreason: R\nrelations:\n  uses: [FR-LOAN-05]"),
    );
    library.write(
        "fr/FR-LOAN-07.md",
        &rule("state: discarded\nreason: R\nreplaces: [FR-LOAN-03]"),
    );
    library.write(
        "fr/FR-LOAN-08.md",
        &rule("state: planned\nrelations:\n  uses: [FR-LOAN-20]\nreplaces: [FR-LOAN-12]"),
    );
    library.write(
        "fr/FR-LOAN-09.md",
        &format!(
            "{RULE}\n#4 is no heading.\n\n```sh\n# neither is this\n```\n\n## Scenario: Two steps each\n\n- **Given** a\n- **And** b\n- **When** c\n- **And** d\n- **Then** e\n- **And** f\n\n## Scenario: Short\n- **Given** a\n- **When** b\n- **Then** c\n"
        ),
    );
    let run = library.run(&["check"]);
    assert_eq!(
        run.stdout, "no problems in 9 requirement(s)\n",
        "{}",
        run.stderr
    );
    assert!(run.success);
}

#[test]
fn a_step_may_continue_on_indented_lines() {
    let library = Library::new("check-wrapped-step");
    library.write(
        "fr/FR-LOAN-07.md",
        &scenario("- **Given** a\n  b\n  c\n- **When**\n  d\n- **Then** e\n\tf"),
    );
    let run = library.run(&["check"]);
    assert!(run.success, "{}", run.stdout);
}

#[test]
fn the_example_of_the_format_page_is_valid() {
    let page = fs::read_to_string("docs/file-format.md").unwrap();
    let block = |start: &str| {
        let from = page.find(start).unwrap() + start.len();
        let length = page[from..].find("```").unwrap();
        page[from..from + length].to_string()
    };
    let library = Library::new("check-page");
    library.write("config.yaml", &block("```yaml\n"));
    library.write("fr/FR-LOAN-12.md", &block("```markdown\n"));
    let run = library.run(&["check"]);
    assert!(run.success, "{}", run.stdout);
}

#[test]
fn reports_problems_of_the_configuration() {
    for (name, old, new, expected) in [
        ("schema", "v1", "v2", "schema `v2` is not supported"),
        ("unknown-entry", "tags:", "goals:", "goals"),
        (
            "no-domains",
            "domains:\n  loan: L\n  user: U\n",
            "",
            "domains",
        ),
        (
            "empty-domains",
            "domains:\n  loan: L\n  user: U\n",
            "domains:\n",
            "this list has no entries, add one or write `{}` at line 4",
        ),
        (
            "empty-tags",
            "tags:\n  fair-access: A\n",
            "tags:\n",
            "this list has no entries, add one or write `{}` at line 7",
        ),
        (
            "domains-as-list",
            "domains:\n  loan: L\n  user: U\n",
            "domains: [loan, user]\n",
            "expected entries such as `name: text` at line 4",
        ),
        (
            "domain-twice",
            "domains:\n",
            "domains:\n  loan: M\n",
            "`loan` is there twice at line 6",
        ),
        (
            "conflict",
            "  loan: L\n",
            "<<<<<<< HEAD\n  loan: L\n=======\n  loan: M\n>>>>>>> two\n",
            "the merge conflict at line 5 is not resolved",
        ),
        ("no-schema", "v1", "", "a value is missing at line 1"),
        (
            "references-no-value",
            "tags:\n",
            "references:\ntags:\n",
            "expected a list such as `[one, two]` at line 7",
        ),
        (
            "references-text",
            "tags:\n",
            "references: tests\ntags:\n",
            "expected a list such as `[one, two]` at line 7",
        ),
        (
            "references-null",
            "tags:\n",
            "references: [~]\ntags:\n",
            "a value is missing at line 7",
        ),
        (
            "references-empty",
            "tags:\n",
            "references: [' ']\ntags:\n",
            "an entry in `references` is empty",
        ),
        ("no-kinds", "kinds:\n  fr: F\n", "", "kinds"),
        (
            "upper-case",
            "tags:\n",
            "tags:\n  Limits: X\n",
            "`Limits` in `tags`",
        ),
        (
            "domain-hyphen",
            "domains:\n",
            "domains:\n  re-order: X\n",
            "`re-order` in `domains`",
        ),
        (
            "no-sentence",
            "loan: L",
            "loan: ''",
            "`loan` in `domains` needs a sentence",
        ),
        (
            "no-value-domain",
            "loan: L",
            "loan:",
            "`loan` in `domains` needs a sentence",
        ),
        (
            "no-value-kind",
            "fr: F",
            "fr:",
            "`fr` in `kinds` needs a sentence",
        ),
        (
            "no-value-tag",
            "fair-access: A",
            "fair-access:",
            "`fair-access` in `tags` needs a sentence",
        ),
    ] {
        assert_problem(name, "config.yaml", &config(old, new), expected);
    }
}

#[test]
fn reports_problems_of_the_file() {
    for (name, path, expected) in [
        ("no-id", "fr/notes.md", "`notes` is not an ID"),
        (
            "one-digit",
            "fr/FR-LOAN-7.md",
            "at least two digits: `FR-LOAN-07`",
        ),
        (
            "wrong-folder",
            "nfr/FR-LOAN-07.md",
            "belongs in the folder `fr`",
        ),
        (
            "no-folder",
            "FR-LOAN-07.md",
            "directly in the folder of its kind",
        ),
        (
            "too-deep",
            "fr/loan/FR-LOAN-07.md",
            "directly in the folder of its kind",
        ),
        (
            "kind",
            "nfr/NFR-LOAN-07.md",
            "the kind `nfr` is not in config.yaml",
        ),
        (
            "domain",
            "fr/FR-LAON-07.md",
            "the domain `laon` is not in config.yaml",
        ),
        ("duplicate", "fr/FR-LOAN-003.md", "same ID as"),
    ] {
        assert_problem(name, path, RULE, expected);
    }
}

#[test]
fn reports_problems_of_the_fields() {
    for (name, content, expected) in [
        (
            "no-fields",
            "Rule.\n".to_string(),
            "start with a line `---`",
        ),
        ("unknown-field", rule("state: active\ngoal: x"), "goal"),
        ("twice", rule("state: active\nstate: active"), "state"),
        ("no-title", RULE.replace("title: T\n", ""), "title"),
        ("no-state", RULE.replace("state: active\n", ""), "state"),
        (
            "empty-title",
            RULE.replace("title: T", "title: ''"),
            "`title` is empty",
        ),
        ("state", rule("state: done"), "done"),
        (
            "tag",
            rule("state: active\ntags: [fair]"),
            "the tag `fair` is not",
        ),
        (
            "no-reason",
            rule("state: retired"),
            "`retired` needs a `reason`",
        ),
        (
            "no-reason-retiring",
            rule("state: retiring"),
            "`retiring` needs a `reason`",
        ),
        (
            "empty-reason",
            rule("state: discarded\nreason: ''"),
            "`discarded` needs a `reason`",
        ),
        (
            "needless-reason",
            rule("state: planned\nreason: R"),
            "`planned` cannot have a `reason`",
        ),
        (
            "comment",
            RULE.replace("title: T", "title: Desk #4"),
            "lost as a comment",
        ),
        (
            "colon",
            RULE.replace("title: T", "title: Desk: closed"),
            "put a value that contains `: ` in quotes at line 2",
        ),
        (
            "conflict-in-fields",
            RULE.replace(
                "title: T\n",
                "<<<<<<< HEAD\ntitle: T\n=======\ntitle: U\n>>>>>>> two\n",
            ),
            "the merge conflict at line 2 is not resolved",
        ),
        (
            "conflict-in-text",
            format!("{RULE}<<<<<<< HEAD\nOne.\n=======\nTwo.\n>>>>>>> two\n"),
            "the merge conflict at line 6 is not resolved",
        ),
        (
            "relation",
            rule("state: active\nrelations:\n  delimits: [FR-LOAN-03]"),
            "delimits",
        ),
    ] {
        assert_problem(name, "fr/FR-LOAN-07.md", &content, expected);
    }
}

#[test]
fn reports_a_circle_of_exceptions_once() {
    let exception_to = |id: &str| {
        rule(&format!(
            "state: active\nrelations:\n  exception_to: [{id}]"
        ))
    };
    assert_problem(
        "circle-of-two",
        "fr/FR-LOAN-03.md",
        &exception_to("FR-LOAN-12"),
        "circle: FR-LOAN-03 -> FR-LOAN-12 -> FR-LOAN-03,",
    );

    let library = Library::new("check-circle-of-three");
    library.write("fr/FR-LOAN-03.md", &exception_to("FR-LOAN-07"));
    library.write("fr/FR-LOAN-07.md", &exception_to("FR-LOAN-12"));
    // Leads into the circle without being a part of it.
    library.write("fr/FR-LOAN-01.md", &exception_to("FR-LOAN-03"));
    let run = library.run(&["check"]);
    assert!(!run.success);
    assert_eq!(run.stdout.lines().count(), 1, "{}", run.stdout);
    assert!(
        run.stdout
            .contains("circle: FR-LOAN-03 -> FR-LOAN-07 -> FR-LOAN-12 -> FR-LOAN-03,"),
        "{}",
        run.stdout
    );
}

#[test]
fn allows_circles_of_uses_and_of_rules_no_longer_in_force() {
    let library = Library::new("check-allowed-circles");
    for (id, other) in [("06", "07"), ("07", "06")] {
        library.write(
            &format!("fr/FR-LOAN-{id}.md"),
            &rule(&format!(
                "state: active\nrelations:\n  uses: [FR-LOAN-{other}]"
            )),
        );
    }
    for (id, other) in [("08", "09"), ("09", "08")] {
        library.write(
            &format!("fr/FR-LOAN-{id}.md"),
            &rule(&format!(
                "state: retired\nreason: R\nrelations:\n  exception_to: [FR-LOAN-{other}]"
            )),
        );
    }
    let run = library.run(&["check"]);
    assert!(run.success, "{}", run.stdout);
}

#[test]
fn reports_problems_of_the_links() {
    for (name, fields, expected) in [
        (
            "missing-exception",
            "relations:\n  exception_to: [FR-LOAN-99]",
            "`exception_to` names FR-LOAN-99, which does not exist",
        ),
        (
            "missing-uses",
            "relations:\n  uses: [FR-LOAN-99]",
            "`uses` names FR-LOAN-99, which does not exist",
        ),
        (
            "missing-replaces",
            "replaces: [FR-LOAN-99]",
            "`replaces` names FR-LOAN-99, which does not exist",
        ),
        (
            "itself",
            "relations:\n  uses: [FR-LOAN-07]",
            "`uses` names the rule itself",
        ),
        (
            "replaces-itself",
            "replaces: [FR-LOAN-07]",
            "`replaces` names the rule itself",
        ),
        (
            "old-target",
            "relations:\n  uses: [FR-LOAN-05]",
            "`uses` names FR-LOAN-05, which is `replaced`",
        ),
    ] {
        assert_problem(
            name,
            "fr/FR-LOAN-07.md",
            &rule(&format!("state: active\n{fields}")),
            expected,
        );
    }
}

#[test]
fn two_rules_may_use_each_other() {
    let library = Library::new("check-mutual-uses");
    for (path, other) in [
        ("fr/FR-LOAN-07.md", "FR-LOAN-08"),
        ("fr/FR-LOAN-08.md", "FR-LOAN-07"),
    ] {
        let fields = format!("state: active\nrelations:\n  uses: [{other}]");
        library.write(path, &rule(&fields));
    }
    let run = library.run(&["check"]);
    assert!(run.success, "{}", run.stdout);
}

#[test]
fn reports_ids_in_the_text_that_do_not_exist_or_no_longer_hold() {
    for (name, text, expected) in [
        (
            "text-missing",
            "Paid as in\n**FR-LOAN-99**.",
            "md:6: the text names FR-LOAN-99, which does not exist",
        ),
        (
            "text-old",
            "See FR-LOAN-05, and again FR-LOAN-05.",
            "md:5: the text names FR-LOAN-05, which is `replaced`",
        ),
        (
            "text-scenario",
            "Rule.\n\n## Scenario: S\n- **Given** a\n- **When** b\n- **Then** FR-LOAN-99 holds",
            "md:10: the text names FR-LOAN-99",
        ),
    ] {
        let content = format!("---\ntitle: T\nstate: active\n---\n{text}\n");
        assert_problem(name, "fr/FR-LOAN-07.md", &content, expected);
    }
}

#[test]
fn reports_ids_in_the_title_that_do_not_exist_or_no_longer_hold() {
    for (name, id, expected) in [
        (
            "title-missing",
            "FR-LOAN-99",
            "md: the `title` names FR-LOAN-99, which does not exist",
        ),
        (
            "title-old",
            "FR-LOAN-05",
            "md: the `title` names FR-LOAN-05, which is `replaced`",
        ),
    ] {
        let content = format!("---\ntitle: As in {id}\nstate: active\n---\nRule.\n");
        assert_problem(name, "fr/FR-LOAN-07.md", &content, expected);
    }
}

#[test]
fn a_reason_without_a_value_counts_as_set() {
    for (name, fields, expected) in [
        (
            "active",
            "state: active\nreason:",
            "a rule that is `active` cannot have a `reason`",
        ),
        (
            "planned-null",
            "state: planned\nreason: null",
            "a rule that is `planned` cannot have a `reason`",
        ),
        (
            "retired",
            "state: retired\nreason:",
            "a rule that is `retired` needs a `reason`",
        ),
    ] {
        let name = format!("reason-no-value-{name}");
        assert_problem(&name, "fr/FR-LOAN-07.md", &rule(fields), expected);
    }
}

#[test]
fn reports_problems_of_the_rationale() {
    for (name, rationale, expected) in [
        ("empty", "' '", "the `rationale` is empty"),
        ("no-value", "", "the `rationale` is empty"),
        ("null", "null", "the `rationale` is empty"),
        (
            "missing",
            "See FR-LOAN-99",
            "the `rationale` names FR-LOAN-99, which does not exist",
        ),
        (
            "old",
            "See FR-LOAN-05",
            "the `rationale` names FR-LOAN-05, which is `replaced`",
        ),
        (
            "hyphen",
            "See FR-LOAN12",
            "the `rationale` names FR-LOAN12, which is not an ID",
        ),
    ] {
        let content = rule(&format!("state: active\nrationale: {rationale}"));
        let name = format!("rationale-{name}");
        assert_problem(&name, "fr/FR-LOAN-07.md", &content, expected);
    }
}

#[test]
fn a_rationale_may_name_what_the_rule_replaces_and_grow_old_with_the_rule() {
    let library = Library::new("check-rationale-fine");
    library.write(
        "fr/FR-LOAN-20.md",
        &rule("state: planned\nreplaces: [FR-LOAN-05]\nrationale: FR-LOAN-05 was too short"),
    );
    library.write(
        "fr/FR-LOAN-07.md",
        &rule("state: retired\nreason: R\nrationale: See FR-LOAN-05"),
    );
    let run = library.run(&["check"]);
    assert!(run.success, "{}", run.stdout);
}

#[test]
fn reports_ids_in_the_configuration_that_do_not_exist_or_no_longer_hold() {
    for (name, old, new, expected) in [
        (
            "config-missing",
            "loan: L",
            "loan: See FR-LOAN-99, and again FR-LOAN-99",
            "`loan` in `domains` names FR-LOAN-99, which does not exist",
        ),
        (
            "config-old",
            "fair-access: A",
            "fair-access: See FR-LOAN-05",
            "`fair-access` in `tags` names FR-LOAN-05, which is `replaced`",
        ),
    ] {
        assert_problem(name, "config.yaml", &config(old, new), expected);
    }
}

#[test]
fn reports_ids_without_the_hyphen_before_the_number() {
    let text = "---\ntitle: T\nstate: active\n---\nRule,\nsee **FR-LOAN3**.\n";
    let expected = "md:6: the text names FR-LOAN3, which is not an ID, write FR-LOAN-03";
    assert_problem("hyphen-text", "fr/FR-LOAN-07.md", text, expected);

    let title = "---\ntitle: As in FR-LOAN99\nstate: active\n---\nRule.\n";
    let expected = "md: the `title` names FR-LOAN99, which is not an ID, write FR-LOAN-99";
    assert_problem("hyphen-title", "fr/FR-LOAN-07.md", title, expected);

    let sentence = config("loan: L", "loan: See FR-LOAN99");
    let expected = "`loan` in `domains` names FR-LOAN99, which is not an ID, write FR-LOAN-99";
    assert_problem("hyphen-config", "config.yaml", &sentence, expected);
}

#[test]
fn names_that_only_resemble_an_id_without_the_hyphen_are_fine() {
    let library = Library::new("check-hyphen-valid");
    library.write(
        "config.yaml",
        &config("loan: L", "loan: L\n  loan2: The second FR-LOAN2"),
    );
    library.write(
        "fr/FR-LOAN-07.md",
        &format!("{RULE}FR-LOAN2, FR-LOAN, FR-OTHER99, AES-LOAN99, FR-LOAN9X and fr-loan99.\n"),
    );
    library.write(
        "fr/FR-LOAN-08.md",
        "---\ntitle: As in FR-LOAN99\nstate: retired\nreason: R\n---\nSee FR-LOAN99.\n",
    );
    let run = library.run(&["check"]);
    assert!(run.success, "{}", run.stdout);
}

#[test]
fn titles_and_the_configuration_may_name_what_holds() {
    let library = Library::new("check-names-valid");
    library.write(
        "config.yaml",
        &config("loan: L", "loan: See FR-LOAN-03 and AES-GCM-256"),
    );
    for (number, title, fields) in [
        ("07", "FR-LOAN-07 builds on FR-LOAN-03", "state: active"),
        ("08", "As in FR-LOAN-99", "state: retired\nreason: R"),
        (
            "09",
            "Unlike FR-LOAN-05",
            "state: active\nreplaces: [FR-LOAN-05]",
        ),
    ] {
        let content = format!("---\ntitle: {title}\n{fields}\n---\nRule.\n");
        library.write(&format!("fr/FR-LOAN-{number}.md"), &content);
    }
    let run = library.run(&["check"]);
    assert!(run.success, "{}", run.stdout);
}

#[test]
fn ids_in_the_text_may_name_what_holds_or_is_replaced_by_the_rule() {
    let library = Library::new("check-text-valid");
    for (number, fields, text) in [
        (
            "07",
            "state: active",
            "FR-LOAN-07 builds on FR-LOAN-03 and FR-LOAN-20.",
        ),
        ("08", "state: active", "Encrypted with AES-GCM-256."),
        (
            "09",
            "state: retired\nreason: R",
            "See FR-LOAN-05 and FR-LOAN-99.",
        ),
        (
            "10",
            "state: active\nreplaces: [FR-LOAN-05]",
            "Unlike FR-LOAN-05.",
        ),
    ] {
        let content = format!("---\ntitle: T\n{fields}\n---\n{text}\n");
        library.write(&format!("fr/FR-LOAN-{number}.md"), &content);
    }
    let run = library.run(&["check"]);
    assert!(run.success, "{}", run.stdout);
}

#[test]
fn reports_rules_that_have_to_be_replaced() {
    let check = |name: &str, old: &str, successors: &[&str]| {
        let library = Library::new(&format!("check-replace-{name}"));
        library.write("fr/FR-LOAN-30.md", &rule(old));
        for (number, state) in successors.iter().enumerate() {
            let path = format!("fr/FR-LOAN-4{number}.md");
            library.write(&path, &rule(&format!("{state}\nreplaces: [FR-LOAN-30]")));
        }
        library.run(&["check"]).stdout
    };
    const DISCARDED: &str = "state: discarded\nreason: R";

    let no_successor = check("none", "state: replaced\nreason: R", &[]);
    assert!(no_successor.contains("FR-LOAN-30.md: is `replaced`, but no other rule"));
    let never_built = check("planned", "state: planned", &["state: planned"]);
    assert!(never_built.contains("FR-LOAN-30.md: is `planned`, but has to be `replaced`"));
    let retired = check("retired", "state: retired\nreason: R", &["state: active"]);
    assert!(retired.contains("FR-LOAN-30.md: is `retired`, but has to be `replaced`"));
    let dropped = check("dropped", "state: retiring\nreason: R", &["state: planned"]);
    assert!(dropped.contains("FR-LOAN-30.md: is `retiring`, which is only for a rule without a successor, but FR-LOAN-40 names it in `replaces`"), "{dropped}");
    let dropped_discarded = check(
        "dropped-discarded",
        "state: retiring\nreason: R",
        &[DISCARDED],
    );
    assert!(dropped_discarded.starts_with("no problems"));
    let all_built = check("built", "state: active", &["state: active", DISCARDED]);
    assert!(
        all_built.contains("FR-LOAN-30.md: is `active`, but has to be `replaced`, as FR-LOAN-40")
    );

    for (name, successors) in [
        ("split", ["state: active", "state: planned"].as_slice()),
        ("discarded", &[DISCARDED]),
    ] {
        let output = check(name, "state: active", successors);
        assert!(output.starts_with("no problems"), "{name}: {output}");
    }
}

#[test]
fn reports_problems_of_the_text_with_their_line() {
    const HEADER: &str = "---\ntitle: T\nstate: active\n---\n";
    const STEPS: &str = "- **Given** a\n- **When** b\n- **Then** c";
    for (name, content, expected) in [
        (
            "no-text",
            HEADER.to_string(),
            "the text of the rule is missing",
        ),
        (
            "no-rule",
            format!("{HEADER}## Scenario: S\n{STEPS}\n"),
            "md:5: the text of the rule is missing",
        ),
        (
            "heading",
            format!("{RULE}\n# Background\nText.\n"),
            "md:7: the heading `# Background` is not allowed",
        ),
        (
            "heading-3",
            format!("{RULE}\n### Scenario: S\n{STEPS}\n"),
            "md:7: the heading",
        ),
        (
            "no-scenario-title",
            format!("{RULE}\n## Scenario:\n{STEPS}\n"),
            "md:7: the scenario has no title",
        ),
        (
            "typo",
            scenario("- **Given** a\n- **Wen** b\n- **Then** c"),
            "md:9: `**Wen**` is not allowed here, expected `**When**` or `**And**`",
        ),
        (
            "no-when",
            scenario("- **Given** a\n- **Then** c"),
            "md:9: `**Then**` is not allowed here",
        ),
        (
            "no-then",
            scenario("- **Given** a\n- **When** b"),
            "md:7: the scenario has no `**Then**`",
        ),
        (
            "no-steps",
            scenario(""),
            "md:7: the scenario has no `**Given**`",
        ),
        (
            "and-first",
            scenario(&format!("- **And** x\n{STEPS}").replace("- **Given** a\n", "")),
            "md:8: `**And**` is not allowed here, expected `**Given**`",
        ),
        (
            "twice-when",
            scenario("- **Given** a\n- **When** b\n- **When** b\n- **Then** c"),
            "md:10: `**When**` is not allowed here",
        ),
        (
            "after-then",
            scenario(&format!("{STEPS}\n- **When** d\n- **Then** e")),
            "md:11: `**When**` is not allowed here, expected `**And**`",
        ),
        (
            "empty-step",
            scenario("- **Given**\n- **When** b\n- **Then** c"),
            "md:8: `**Given**` has no text",
        ),
        (
            "other-line",
            scenario(&format!("{STEPS}\nMore text.")),
            "md:11: only steps such as",
        ),
        (
            "indented-after-blank-line",
            scenario(&format!("{STEPS}\n\n  More text.")),
            "md:12: only steps such as",
        ),
        (
            "nested-list",
            scenario("- **Given** a\n  - b\n- **When** c\n- **Then** d"),
            "md:9: only steps such as",
        ),
        (
            "typo-after-wrapped-step",
            scenario("- **Given** a\n  b\n- **Wen** c\n- **Then** d"),
            "md:10: `**Wen**` is not allowed here",
        ),
    ] {
        assert_problem(name, "fr/FR-LOAN-07.md", &content, expected);
    }
}

#[test]
fn reports_all_problems_at_once() {
    let library = Library::new("check-all");
    library.write(
        "fr/FR-LOAN-07.md",
        "---\ntitle: ''\nstate: retired\n---\n# Heading\n",
    );
    library.write("fr/FR-LOAN-08.md", "no fields");
    let run = library.run(&["check"]);
    assert_eq!(run.stdout.lines().count(), 5, "{}", run.stdout);
    assert_eq!(run.stderr, "error: 5 problem(s) in 7 requirement(s)\n");
}
