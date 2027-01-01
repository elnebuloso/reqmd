//! Measures at which place `related` shows the rules expected for the drafts in `tests/search/drafts.yaml`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;

const RESULTS: &str = "tests/search/results.md";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    kind: String,
    #[serde(default)]
    held_back: bool,
    title: String,
    text: String,
    expected: Vec<String>,
}

/// The output of `reqmd` for the made-up rules in `tests/search`.
fn reqmd(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_reqmd"))
        .args(args)
        .current_dir("tests/search")
        .output()
        .unwrap();
    let error = String::from_utf8(output.stderr).unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "{args:?}: {text}{error}");
    text
}

/// The IDs at the start of the lines that introduce a rule.
fn ids(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.split_once("  "))
        .map(|(id, _)| id)
        .filter(|id| id.starts_with("FR-") || id.starts_with("NFR-"))
        .collect()
}

/// The place of each expected rule among the best matches, starting with 1.
fn places(draft: &Draft) -> Vec<Option<usize>> {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("search-draft.md");
    let Draft { title, text, .. } = draft;
    fs::write(
        &path,
        format!("---\ntitle: {title}\nstate: planned\n---\n{text}\n"),
    )
    .unwrap();
    let output = reqmd(&["related", path.to_str().unwrap()]);
    let (matches, _) = output.split_once("=== Direct neighbours").unwrap();
    let found = ids(matches);
    let place = |id: &String| found.iter().position(|f| f == id).map(|index| index + 1);
    draft.expected.iter().map(place).collect()
}

fn row(name: &str, places: &[Option<usize>]) -> String {
    let within = |last: usize| {
        let found = places.iter().flatten().filter(|p| **p <= last).count();
        format!("{found} ({} %)", found * 100 / places.len())
    };
    format!(
        "| {name} | {} | {} | {} | {} |\n",
        places.len(),
        within(5),
        within(10),
        within(20)
    )
}

#[test]
fn the_search_finds_the_expected_rules_as_well_as_recorded() {
    let rules = reqmd(&["list"]);
    let in_force = ids(&rules);
    let yaml = fs::read_to_string("tests/search/drafts.yaml").unwrap();
    let drafts: Vec<Draft> = serde_saphyr::from_str(&yaml).unwrap();

    let mut kinds: BTreeMap<&str, Vec<Option<usize>>> = BTreeMap::new();
    let (mut open, mut held_back) = (Vec::new(), Vec::new());
    let mut single = String::new();
    for draft in &drafts {
        for id in &draft.expected {
            assert!(in_force.contains(&id.as_str()), "{id} is not in force");
        }
        let places = places(draft);
        kinds.entry(&draft.kind).or_default().extend(&places);
        if draft.held_back {
            held_back.extend(places);
            continue;
        }
        for (id, place) in draft.expected.iter().zip(&places) {
            let place = place.map_or("not found".to_string(), |p| p.to_string());
            single += &format!("| {} | {} | {id} | {place} |\n", draft.kind, draft.title);
        }
        open.extend(places);
    }

    let all = [open.clone(), held_back.clone()].concat();
    let by_kind: String = kinds.iter().map(|(kind, p)| row(kind, p)).collect();
    let results = format!(
        "# Results of the search\n\n\
         Written by `make search`, do not edit. {} drafts, {} rules in force.\n\n\
         | Expected rules | Number | In the first 5 | In the first 10 | In the first 20 |\n\
         | --- | --- | --- | --- | --- |\n\
         {}{}{}{by_kind}\n\
         ## Each draft\n\n\
         Those held back are left out.\n\n\
         | Kind | Draft | Expected | Place |\n| --- | --- | --- | --- |\n{single}",
        drafts.len(),
        in_force.len(),
        row("**all**", &all),
        row("not held back", &open),
        row("held back", &held_back),
    );
    if std::env::var_os("UPDATE_SEARCH_RESULTS").is_some() {
        fs::write(RESULTS, &results).unwrap();
        return;
    }
    let recorded = fs::read_to_string(RESULTS).unwrap();
    assert!(
        results == recorded,
        "the search ranks differently than recorded in {RESULTS}, run `make search` and look at the diff:\n{results}"
    );
}

#[test]
fn the_made_up_rules_are_valid() {
    reqmd(&["check"]);
}
