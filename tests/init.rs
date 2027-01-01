mod common;

use std::fs;
use std::path::PathBuf;

use common::Library;

const START: &str = "<!-- REQMD GUIDELINES START -->";
const END: &str = "<!-- REQMD GUIDELINES END -->";

fn empty(name: &str) -> Library {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    Library { folder }
}

fn init(library: &Library) -> String {
    let run = library.run(&["init"]);
    assert!(run.success, "{}", run.stderr);
    run.stdout
}

/// Returns `AGENTS.md` after `init` ran on a file with this content.
fn agents(library: &Library, content: &str) -> String {
    fs::write(library.folder.join("AGENTS.md"), content).unwrap();
    init(library);
    library.read("AGENTS.md")
}

#[test]
fn an_empty_folder_becomes_a_valid_project_and_a_second_run_changes_nothing() {
    let library = empty("init-empty");
    init(&library);
    let agents = library.read("AGENTS.md");
    assert!(agents.starts_with(START) && agents.ends_with(&format!("{END}\n")));
    assert!(agents.contains("reqmd agent-instructions"));
    let config = library.read(".requirements/config.yaml");
    assert!(config.starts_with("schema: v1\n"));
    let check = library.run(&["check"]);
    assert!(check.success, "{}{}", check.stdout, check.stderr);

    init(&library);
    assert_eq!(library.read("AGENTS.md"), agents);
    assert_eq!(library.read(".requirements/config.yaml"), config);
}

#[test]
fn an_existing_configuration_stays_as_it_is() {
    let library = Library::new("init-config");
    let before = library.read(".requirements/config.yaml");
    init(&library);
    assert_eq!(library.read(".requirements/config.yaml"), before);
}

#[test]
fn the_block_is_added_after_what_is_there() {
    let library = empty("init-append");
    for (before, gap) in [("# Guide\n", "\n"), ("# Guide", "\n\n")] {
        let after = agents(&library, before);
        assert!(
            after.starts_with(&format!("{before}{gap}{START}\n")),
            "{after}"
        );
    }
    let after = agents(&library, "# Guide\r\n");
    assert!(after.starts_with(&format!("# Guide\r\n\r\n{START}\r\n")));
    assert_eq!(after.matches('\n').count(), after.matches("\r\n").count());
}

#[test]
fn an_outdated_block_is_renewed_and_nothing_else_changes() {
    let library = empty("init-outdated");
    let current = agents(&library, "");
    let block = current.trim_end();
    let old = format!("# Guide \n\n{START}\nold\n{END}\n\n\nMore  ");
    assert_eq!(
        agents(&library, &old),
        format!("# Guide \n\n{block}\n\n\nMore  ")
    );
}

#[test]
fn broken_markers_are_refused_and_nothing_is_written() {
    let library = empty("init-broken");
    for content in [
        START.to_string(),
        END.to_string(),
        format!("{END}\n{START}"),
        format!("{START}\n{START}\n{END}"),
    ] {
        fs::write(library.folder.join("AGENTS.md"), &content).unwrap();
        let run = library.run(&["init"]);
        assert!(!run.success);
        assert!(run.stderr.contains("AGENTS.md"), "{}", run.stderr);
        assert_eq!(library.read("AGENTS.md"), content);
        assert!(!library.folder.join(".requirements").exists());
    }
}

#[test]
fn a_folder_inside_of_a_project_is_refused() {
    let library = Library::new("init-inside");
    fs::create_dir(library.folder.join("src")).unwrap();
    let run = library.run_in("src", &["init"]);
    assert!(!run.success);
    assert!(run.stderr.contains("belongs to"), "{}", run.stderr);
    assert!(!library.folder.join("src/.requirements").exists());
}

#[test]
fn the_instructions_are_printed_without_a_project_and_their_example_is_valid() {
    let library = empty("init-instructions");
    let run = library.run(&["agent-instructions"]);
    assert!(run.success, "{}", run.stderr);

    let (_, rest) = run.stdout.split_once("```markdown\n").unwrap();
    let (example, _) = rest.split_once("```").unwrap();
    let draft: String = example.lines().map(|l| format!("{}\n", l.trim())).collect();
    init(&library);
    let config = library.read(".requirements/config.yaml");
    let config = config.replace("domains: {}", "domains:\n  loan: Borrowing books");
    library.write("config.yaml", &config);
    fs::write(library.folder.join("draft.md"), draft).unwrap();
    let created = library.run(&[
        "create",
        "draft.md",
        "--prefix",
        "FR-LOAN",
        "--search-words=zebra",
    ]);
    assert!(created.success, "{}", created.stderr);
    let check = library.run(&["check"]);
    assert!(check.success, "{}", check.stdout);
}
