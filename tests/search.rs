//! Measures at which place `related` shows the rules expected for the drafts in `tests/search/drafts.yaml`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::thread;

use serde::Deserialize;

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

/// The place of each expected rule in the short list that agents get.
fn places_for_query(query: &Query) -> Vec<Option<usize>> {
    let Query {
        text, search_words, ..
    } = query;
    let output = reqmd(&["related", "--text", text, "--search-words", search_words]);
    let (lines, _) = output.split_once("\n\n").unwrap();
    let found: Vec<&str> = lines
        .lines()
        .map(|l| l.split(' ').next().unwrap())
        .collect();
    let place = |id: &String| found.iter().position(|f| f == id).map(|index| index + 1);
    query.expected.iter().map(place).collect()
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
    let yaml = fs::read_to_string("tests/search/drafts.yaml").unwrap();
    let drafts: Vec<Draft> = serde_saphyr::from_str(&yaml).unwrap();

    let yaml = fs::read_to_string("tests/search/queries.yaml").unwrap();
    let queries: Vec<Query> = serde_saphyr::from_str(&yaml).unwrap();
    let of_agents: Vec<Option<usize>> = queries.iter().flat_map(places_for_query).collect();
    let shown = of_agents.iter().flatten().count();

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
         ## Queries of agents\n\n\
         What agents really searched for when they were asked to change a rule, and the third rule that the change\n\
         contradicts. They get a shorter list with up to 30 rules, which shows **{shown} of {}** of these rules.\n\n\
         {TABLE_HEAD}{}\n\
         ## With search words\n\n{}\n\
         ## Without search words\n\n{}\n\
         ## Each draft\n\n\
         The place is the position in the list that `reqmd` shows, 1 is the top. Those held back are left out.\n\n\
         | Kind | Draft | Expected | Place without search words | Place with them |\n\
         | --- | --- | --- | --- | --- |\n{single}",
        drafts.len(),
        in_force.len(),
        of_agents.len(),
        row("**all**", &of_agents),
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
}
