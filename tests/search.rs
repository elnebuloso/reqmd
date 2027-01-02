//! Measures at which place `related` shows the rules expected for the drafts in `tests/search/drafts.yaml`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;

use serde::Deserialize;
use serde::de::DeserializeOwned;

const RESULTS: &str = "tests/search/results.md";

const TABLE_HEAD: &str = "\
| Expected rules | Number | In the first 5 | In the first 10 | In the first 20 |
| --- | --- | --- | --- | --- |
";

const EXPLANATION: &str = "\
## What you see here

Before a new rule is written, `reqmd` shows up to 20 existing rules that could contradict it. A rule that is missing in this
list is easily overlooked. So for each draft of a new rule it was written down beforehand which existing rules have to be shown.
The tables count how many of them really are.

For example, the draft \"An offered place is held for 24 hours\" contradicts the rule `FR-WAIT-03`, which says 12 hours. If
`FR-WAIT-03` is the third rule in the list, it counts as found in the first 5, the first 10 and the first 20.

## How to read the numbers

- **In the first 20** matters most: for a draft in a file, everything below is not shown at all. 100 % means that no expected
  rule was missed.
- **In the first 5** says how far up they are. It matters less, as every rule shown has to be judged.
- **With search words** is how `reqmd create` and `reqmd replace` work: whoever writes the rule also names other words for the
  same things. **Without** is the search with the draft alone.
- **Held back** drafts were never looked at one by one to improve the search. If they do much worse than the others, the search
  was only tuned to the known drafts.
- With only 8 to 11 rules per kind, one rule more or less changes the share by about 10 points.

| Kind | How the draft relates to the expected rule |
| --- | --- |
| duplicate | says the same in other words |
| exception | is a special case that deviates from the rule |
| only another number | contradicts it only by a number, such as 24 instead of 12 hours |
| other domain | contradicts a rule that is mostly about another subject |
| other words | contradicts it, but uses other words for the same things |
| same words | contradicts it and uses the same words |

The numbers do not say whether an agent recognises the contradiction once it sees the rule, and they come from made-up rules.
More about the method: [README.md](README.md)
";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    kind: String,
    #[serde(default)]
    held_back: bool,
    title: String,
    text: String,
    search_words: String,
    expected: Vec<String>,
}

/// What an agent searched for with `related --text`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query {
    text: String,
    search_words: String,
    expected: Vec<String>,
}

/// The output of `reqmd` for the 230 made-up rules in `tests/search`.
fn reqmd(args: &[&str]) -> String {
    reqmd_in(Path::new("tests/search"), args)
}

fn reqmd_in(folder: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_reqmd"))
        .args(args)
        .current_dir(folder)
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
fn places(number: usize, draft: &Draft, options: &[&str]) -> Vec<Option<usize>> {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("search-{number}.md"));
    let Draft { title, text, .. } = draft;
    fs::write(
        &path,
        format!("---\ntitle: {title}\nstate: planned\n---\n{text}\n"),
    )
    .unwrap();
    let output = reqmd(&[&["related", path.to_str().unwrap()], options].concat());
    let (matches, _) = output.split_once("=== Direct neighbours").unwrap();
    let found = ids(matches);
    let place = |id: &String| found.iter().position(|f| f == id).map(|index| index + 1);
    draft.expected.iter().map(place).collect()
}

/// Puts the 230 rules and the 770 others into one folder.
fn all_rules(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    for kind in ["fr", "nfr"] {
        let target = folder.join(".requirements").join(kind);
        fs::create_dir_all(&target).unwrap();
        for source in ["tests/search/.requirements", "tests/search/more"] {
            for file in fs::read_dir(Path::new(source).join(kind)).unwrap() {
                let file = file.unwrap();
                fs::copy(file.path(), target.join(file.file_name())).unwrap();
            }
        }
    }
    let config = folder.join(".requirements/config.yaml");
    fs::copy("tests/search/more/config.yaml", config).unwrap();
    folder
}

/// The place of each expected rule in the short list that agents get, all queries at the same time.
fn places_in_short_list(folder: &Path, queries: &[Query]) -> Vec<Option<usize>> {
    let places = |query: &Query| -> Vec<Option<usize>> {
        let Query {
            text, search_words, ..
        } = query;
        let args = ["related", "--text", text, "--search-words", search_words];
        let output = reqmd_in(folder, &args);
        let (lines, _) = output.split_once("\n\n").unwrap();
        let found: Vec<&str> = lines
            .lines()
            .map(|l| l.split(' ').next().unwrap())
            .collect();
        let place = |id: &String| found.iter().position(|f| f == id).map(|index| index + 1);
        query.expected.iter().map(place).collect()
    };
    thread::scope(|scope| {
        let mut running = Vec::new();
        for query in queries {
            running.push(scope.spawn(move || places(query)));
        }
        running
            .into_iter()
            .flat_map(|run| run.join().unwrap())
            .collect()
    })
}

fn short_list_row(name: &str, rules: usize, places: &[Option<usize>]) -> String {
    let within = |last: usize| {
        let found = places.iter().flatten().filter(|p| **p <= last).count();
        format!("{found} ({} %)", found * 100 / places.len())
    };
    format!(
        "| {name} | {rules} | {} | {} | {} | {} | {} |\n",
        places.len(),
        within(10),
        within(20),
        within(30),
        within(usize::MAX)
    )
}

fn queries_of(drafts: &[Draft]) -> Vec<Query> {
    let query = |draft: &Draft| Query {
        text: draft.text.clone(),
        search_words: draft.search_words.clone(),
        expected: draft.expected.clone(),
    };
    drafts.iter().map(query).collect()
}

fn read<T: DeserializeOwned>(path: &str) -> Vec<T> {
    serde_saphyr::from_str(&fs::read_to_string(path).unwrap()).unwrap()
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

/// One table with the totals and the kinds.
fn table(drafts: &[Draft], places: &[Vec<Option<usize>>]) -> String {
    let mut kinds: BTreeMap<&str, Vec<Option<usize>>> = BTreeMap::new();
    let (mut open, mut held_back) = (Vec::new(), Vec::new());
    for (draft, places) in drafts.iter().zip(places) {
        kinds.entry(&draft.kind).or_default().extend(places);
        let group = if draft.held_back {
            &mut held_back
        } else {
            &mut open
        };
        group.extend(places);
    }
    let by_kind: String = kinds.iter().map(|(kind, p)| row(kind, p)).collect();
    format!(
        "{TABLE_HEAD}{}{}{}{by_kind}",
        row("**all**", &places.concat()),
        row("not held back", &open),
        row("held back", &held_back),
    )
}

#[test]
fn the_search_finds_the_expected_rules_as_well_as_recorded() {
    let rules = reqmd(&["list"]);
    let in_force = ids(&rules);
    let drafts: Vec<Draft> = read("tests/search/drafts.yaml");

    let small = Path::new("tests/search");
    let large = all_rules("search-all-rules");
    let new_rules = queries_of(&drafts);
    let new_rules_against_others = queries_of(&read("tests/search/more/drafts.yaml"));
    let changes: Vec<Query> = read("tests/search/queries.yaml");
    let changes_against_others: Vec<Query> = read("tests/search/more/queries.yaml");
    let mut short_lists = String::new();
    for (name, folder, rules, queries) in [
        ("new rule", small, 230, &new_rules),
        ("new rule", &large, 1000, &new_rules),
        (
            "new rule against one of the 770",
            &large,
            1000,
            &new_rules_against_others,
        ),
        ("changed rule", small, 230, &changes),
        ("changed rule", &large, 1000, &changes),
        (
            "changed rule against one of the 770",
            &large,
            1000,
            &changes_against_others,
        ),
    ] {
        let places = places_in_short_list(folder, queries);
        short_lists += &short_list_row(name, rules, &places);
    }

    // At the same time, as one after the other takes ten seconds.
    let (without, with): (Vec<_>, Vec<_>) = thread::scope(|scope| {
        let mut running = Vec::new();
        for (number, draft) in drafts.iter().enumerate() {
            running.push(scope.spawn(move || {
                let words = ["--search-words", draft.search_words.as_str()];
                (places(number, draft, &[]), places(number, draft, &words))
            }));
        }
        running.into_iter().map(|run| run.join().unwrap()).unzip()
    });
    let mut single = String::new();
    for ((draft, plain), helped) in drafts.iter().zip(&without).zip(&with) {
        for (index, id) in draft.expected.iter().enumerate() {
            assert!(in_force.contains(&id.as_str()), "{id} is not in force");
            let show = |place: Option<usize>| place.map_or("not found".into(), |p| p.to_string());
            if !draft.held_back {
                single += &format!(
                    "| {} | {} | {id} | {} | {} |\n",
                    draft.kind,
                    draft.title,
                    show(plain[index]),
                    show(helped[index])
                );
            }
        }
    }

    let results = format!(
        "# Results of the search\n\n\
         Written by `make search`, do not edit. {} drafts, {} rules in force.\n\n\
         {EXPLANATION}\n\
         ## What agents get, with 230 and with 1000 rules\n\n\
         `reqmd related --text` shows agents the 30 closest rules and up to 20 more of the domain of the best match. A changed\n\
         rule is harder: the query is about the rule that changes, and the expected rule is a third one that stands against the\n\
         change. All these queries were worded by agents. Some of the changes contradict two rules, and each of them is counted.\n\n\
         | Query for a | Rules in the set | Expected rules | In the first 10 | In the first 20 | In the first 30 | In the whole list |\n\
         | --- | --- | --- | --- | --- | --- | --- |\n{short_lists}\n\
         The tables below are about drafts in a file and the 230 rules.\n\n\
         ## With search words\n\n{}\n\
         ## Without search words\n\n{}\n\
         ## Each draft\n\n\
         The place is the position in the list that `reqmd` shows, 1 is the top. Those held back are left out.\n\n\
         | Kind | Draft | Expected | Place without search words | Place with them |\n\
         | --- | --- | --- | --- | --- |\n{single}",
        drafts.len(),
        in_force.len(),
        table(&drafts, &with),
        table(&drafts, &without),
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
    reqmd_in(&all_rules("search-check"), &["check"]);
}
