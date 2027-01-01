mod common;

use std::fs;

use common::Library;

/// A library that searches `references` and has these files beside `.requirements`.
fn library(name: &str, references: &str, files: &[(&str, &[u8])]) -> Library {
    let library = Library::new(&format!("references-{name}"));
    let config = library.read(".requirements/config.yaml");
    library.write(
        "config.yaml",
        &format!("{config}references: {references}\n"),
    );
    for (path, content) in files {
        let path = library.folder.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    library
}

#[test]
fn reports_wrong_ids_with_file_and_line() {
    let library = library(
        "wrong",
        "[tests, notes.md]",
        &[
            ("tests/b.py", b"# FR-LOAN-03\n\n# FR-LOAN-05, FR-LOAN-05\n"),
            ("tests/a/deep.py", b"test(\"FR-LOAN-99: x\")\n"),
            ("notes.md", b"caf\xe9 FR-LOAN12\n"),
            ("elsewhere.md", b"FR-LOAN-99\n"),
        ],
    );
    let run = library.run(&["check"]);
    assert!(!run.success);
    assert_eq!(
        run.stdout,
        "tests/a/deep.py:1: names FR-LOAN-99, which does not exist or cannot be read\n\
         tests/b.py:3: names FR-LOAN-05, which is `replaced`\n\
         notes.md:1: names FR-LOAN12, which is not an ID, write FR-LOAN-12\n"
    );
}

#[test]
fn rules_that_hold_and_other_names_are_fine() {
    let library = library(
        "fine",
        "[tests]",
        &[("tests/a.py", b"FR-LOAN-03 FR-LOAN-20 AES-GCM-256\n")],
    );
    let run = library.run(&["check"]);
    assert!(run.success, "{}", run.stdout);
}

#[test]
fn hidden_and_binary_files_are_skipped_below_a_listed_path() {
    let library = library(
        "skipped",
        "[.]",
        &[
            (".cache/a.txt", b"FR-LOAN-99\n"),
            ("image.bin", b"\0FR-LOAN-99\n"),
        ],
    );
    let run = library.run(&["check"]);
    assert!(run.success, "{}", run.stdout);
}

#[test]
fn a_hidden_folder_can_be_listed_itself() {
    let library = library("hidden", "[.ci]", &[(".ci/a.yml", b"FR-LOAN-99\n")]);
    let run = library.run(&["check"]);
    assert!(run.stdout.starts_with(".ci/a.yml:1: names FR-LOAN-99"));
}

#[test]
fn reports_a_listed_path_that_does_not_exist() {
    let library = library("missing", "[test]", &[]);
    let run = library.run(&["check"]);
    assert!(!run.success);
    assert!(
        run.stdout
            .starts_with(".requirements/config.yaml: `test` in `references` cannot be read"),
        "{}",
        run.stdout
    );
}

#[test]
fn paths_are_relative_to_the_project_when_run_in_a_subfolder() {
    let library = library("subfolder", "[tests]", &[("tests/a.py", b"FR-LOAN-99\n")]);
    let run = library.run_in("tests", &["check"]);
    assert!(run.stdout.starts_with("a.py:1: "), "{}", run.stdout);
}

#[test]
fn a_rule_can_be_retired_while_a_test_still_names_it() {
    let library = library("retire", "[tests]", &[("tests/a.py", b"FR-LOAN-03\n")]);
    let run = library.run(&["retire", "FR-LOAN-03", "--reason", "R"]);
    assert!(run.success, "{}", run.stderr);
    let run = library.run(&["check"]);
    assert!(
        run.stdout
            .contains("tests/a.py:1: names FR-LOAN-03, which is `retired`"),
        "{}",
        run.stdout
    );
}
