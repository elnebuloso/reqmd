use std::collections::{BTreeSet, VecDeque};
use std::path::Path;

use crate::project::Project;
use crate::requirement::{Id, Requirement, State, ids_in, words};

/// Returns one message with path and reason for each violation of the file format.
pub fn run(project: &Project) -> Vec<String> {
    let mut problems = config(project);
    let mut previous: Option<&Requirement> = None;
    for requirement in &project.requirements {
        let mut found = file(project, requirement);
        if let Some(previous) = previous.filter(|p| p.id == requirement.id) {
            found.push(format!("has the same ID as {}", previous.path));
        }
        found.extend(fields(project, requirement));
        found.extend(links(project, requirement));
        found.extend(circle(project, requirement));
        found.extend(replacing(project, requirement));
        problems.extend(
            found
                .iter()
                .map(|reason| format!("{}: {reason}", requirement.path)),
        );
        let mut in_text = text(&requirement.text);
        in_text.extend(mentions(project, requirement));
        in_text.sort_by_key(|(line, _)| *line);
        problems.extend(in_text.iter().map(|(line, reason)| {
            format!(
                "{}:{}: {reason}",
                requirement.path,
                requirement.text_line + line
            )
        }));
        previous = Some(requirement);
    }
    problems
}

fn config(project: &Project) -> Vec<String> {
    let config = &project.config;
    let mut problems = Vec::new();
    for (list, entries, extra) in [
        ("kinds", &config.kinds, ""),
        ("domains", &config.domains, ""),
        ("tags", &config.tags, "-"),
    ] {
        for (key, sentence) in entries {
            let is_allowed =
                |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || extra.contains(c);
            if !key.starts_with(|c: char| c.is_ascii_lowercase()) || !key.chars().all(is_allowed) {
                problems.push(format!(
                    "{}: `{key}` in `{list}` has to consist of lower case letters and digits",
                    project.config_path
                ));
            }
            if sentence.trim().is_empty() {
                problems.push(format!(
                    "{}: `{key}` in `{list}` needs a sentence that says what belongs there",
                    project.config_path
                ));
            }
            let named: BTreeSet<Id> = ids_in(sentence).collect();
            let wrong = named.iter().filter_map(|id| wrong_name(project, id));
            for reason in wrong.chain(without_hyphen(project, sentence)) {
                problems.push(format!(
                    "{}: `{key}` in `{list}` {reason}",
                    project.config_path
                ));
            }
        }
    }
    problems
}

fn file(project: &Project, requirement: &Requirement) -> Vec<String> {
    let mut problems = Vec::new();
    let path = Path::new(&requirement.path);
    let (kind, domain) = (requirement.id.kind(), requirement.id.domain());
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    if name.rsplit('-').next().is_some_and(|n| n.len() < 2) {
        problems.push(format!(
            "the number needs at least two digits: `{}`",
            requirement.id
        ));
    }
    if path.parent().and_then(Path::file_name) != Some(kind.as_ref()) {
        problems.push(format!("the file belongs in the folder `{kind}`"));
    }
    if !project.config.kinds.contains_key(&kind) {
        problems.push(format!("the kind `{kind}` is not in config.yaml"));
    }
    if !project.config.domains.contains_key(&domain) {
        problems.push(format!("the domain `{domain}` is not in config.yaml"));
    }
    problems
}

fn fields(project: &Project, requirement: &Requirement) -> Vec<String> {
    let header = &requirement.header;
    let mut problems = Vec::new();
    if header.title.trim().is_empty() {
        problems.push("the `title` is empty".to_string());
    }
    if header
        .rationale
        .as_ref()
        .is_some_and(|r| r.trim().is_empty())
    {
        problems.push("the `rationale` is empty".to_string());
    }
    for tag in &header.tags {
        if !project.config.tags.contains_key(tag) {
            problems.push(format!("the tag `{tag}` is not in config.yaml"));
        }
    }
    let state = header.state;
    if !state.no_longer_holds() {
        for (field, id) in requirement.field_mentions() {
            let wrong = wrong_name(project, &id);
            problems.extend(wrong.map(|reason| format!("the `{field}` {reason}")));
        }
        let rationale = header.rationale.as_deref().unwrap_or_default();
        for (field, text) in [("title", header.title.as_str()), ("rationale", rationale)] {
            let wrong = without_hyphen(project, text).into_iter();
            problems.extend(wrong.map(|reason| format!("the `{field}` {reason}")));
        }
    }
    let has_reason = header.reason.as_ref().is_some_and(|r| !r.trim().is_empty());
    if state.needs_reason() && !has_reason {
        problems.push(format!("a rule that is `{state}` needs a `reason`"));
    }
    if !state.needs_reason() && header.reason.is_some() {
        problems.push(format!("a rule that is `{state}` cannot have a `reason`"));
    }
    problems
}

fn links(project: &Project, requirement: &Requirement) -> Vec<String> {
    let header = &requirement.header;
    let mut problems = Vec::new();
    for (field, targets) in [
        ("exception_to", &header.relations.exception_to),
        ("uses", &header.relations.uses),
        ("replaces", &header.replaces),
    ] {
        for id in targets {
            if *id == requirement.id {
                problems.push(format!("`{field}` names the rule itself"));
                continue;
            }
            let Some(target) = project.requirements.iter().find(|r| r.id == *id) else {
                problems.push(format!(
                    "`{field}` names {id}, which does not exist or cannot be read"
                ));
                continue;
            };
            let state = target.header.state;
            if field != "replaces" && !header.state.no_longer_holds() && state.no_longer_holds() {
                problems.push(format!("`{field}` names {id}, which is `{state}`"));
            }
        }
    }
    problems
}

/// Finds the shortest circle of exceptions in which `requirement` has the lowest ID, so that each is reported only once.
fn circle(project: &Project, requirement: &Requirement) -> Option<String> {
    if requirement.header.state.no_longer_holds() {
        return None;
    }
    let mut paths = VecDeque::from([vec![requirement]]);
    let mut seen = BTreeSet::new();
    while let Some(path) = paths.pop_front() {
        for id in &path[path.len() - 1].header.relations.exception_to {
            if *id == requirement.id && path.len() > 1 {
                let ids: Vec<String> = path.iter().map(|r| r.id.to_string()).collect();
                return Some(format!(
                    "`exception_to` runs in a circle: {} -> {id}, remove it from the rule that is no exception",
                    ids.join(" -> ")
                ));
            }
            let next = project
                .requirements
                .iter()
                .find(|r| r.id == *id && !r.header.state.no_longer_holds());
            if let Some(next) = next
                && *id > requirement.id
                && seen.insert(id)
            {
                paths.push_back([&path[..], &[next]].concat());
            }
        }
    }
    None
}

/// Returns the violations with their line, counted from the start of the text.
fn mentions(project: &Project, requirement: &Requirement) -> Vec<(usize, String)> {
    if requirement.header.state.no_longer_holds() {
        return Vec::new();
    }
    let named = requirement.mentions().into_iter();
    let wrong = named.filter_map(|(line, id)| Some((line, wrong_name(project, &id)?)));
    let malformed = requirement
        .text
        .lines()
        .enumerate()
        .flat_map(|(line, text)| {
            let reasons = without_hyphen(project, text).into_iter();
            reasons.map(move |reason| (line, reason))
        });
    wrong
        .chain(malformed)
        .map(|(line, reason)| (line, format!("the text {reason}")))
        .collect()
}

/// Reports names such as `FR-LOAN12`, but only with a kind and a domain of the project, as other names look alike.
pub fn without_hyphen(project: &Project, text: &str) -> BTreeSet<String> {
    let config = &project.config;
    let meant = |word: &str| -> Option<Id> {
        let (kind, rest) = word.split_once('-')?;
        let is_domain = config.domains.keys().any(|d| d.to_uppercase() == rest);
        if is_domain || !config.kinds.keys().any(|k| k.to_uppercase() == kind) {
            return None;
        }
        config.domains.keys().find_map(|domain| {
            let domain = domain.to_uppercase();
            let number = rest.strip_prefix(&domain)?;
            format!("{kind}-{domain}-{number}").parse().ok()
        })
    };
    words(text)
        .filter_map(|word| Some((word, meant(word)?)))
        .map(|(word, id)| format!("names {word}, which is not an ID, write {id}"))
        .collect()
}

/// Says why `id` must not be named, if it does not exist or no longer holds.
pub fn wrong_name(project: &Project, id: &Id) -> Option<String> {
    // Other names look like an ID too, such as `AES-GCM-256`.
    if !project.config.kinds.contains_key(&id.kind()) {
        return None;
    }
    let Some(target) = project.requirements.iter().find(|r| r.id == *id) else {
        return Some(format!(
            "names {id}, which does not exist or cannot be read"
        ));
    };
    let state = target.header.state;
    state
        .no_longer_holds()
        .then(|| format!("names {id}, which is `{state}`"))
}

fn replacing(project: &Project, requirement: &Requirement) -> Option<String> {
    let state = requirement.header.state;
    if state == State::Replaced {
        return successors(project, &requirement.id)
            .next()
            .is_none()
            .then(|| "is `replaced`, but no other rule names it in `replaces`".to_string());
    }
    if let Some(successor) = due_successor(project, requirement) {
        return Some(format!(
            "is `{state}`, but has to be `replaced`, as {} takes its place",
            successor.id
        ));
    }
    let successor = successors(project, &requirement.id)
        .find(|r| state == State::Retiring && r.header.state != State::Discarded)?;
    Some(format!(
        "is `{state}`, which is only for a rule without a successor, but {} names it in `replaces`",
        successor.id
    ))
}

fn successors<'a>(project: &'a Project, id: &'a Id) -> impl Iterator<Item = &'a Requirement> {
    project
        .requirements
        .iter()
        .filter(move |r| r.id != *id && r.header.replaces.contains(id))
}

/// A successor that is reason enough for a rule not yet `replaced` to become it now.
pub fn due_successor<'a>(
    project: &'a Project,
    requirement: &'a Requirement,
) -> Option<&'a Requirement> {
    let mut kept = successors(project, &requirement.id)
        .filter(|r| r.header.state != State::Discarded)
        .peekable();
    let first = *kept.peek()?;
    let waits = matches!(requirement.header.state, State::Active | State::Retiring)
        && kept.any(|r| r.header.state == State::Planned);
    (!waits).then_some(first)
}

const STEPS: [&str; 3] = ["Given", "When", "Then"];

/// Returns the violations with their line, counted from the start of the text.
// shortcut: headings underlined with `===` or `---` are not noticed, use a Markdown parser if they turn up
fn text(text: &str) -> Vec<(usize, String)> {
    let mut problems = Vec::new();
    if text.is_empty() || is_heading(text.lines().next().unwrap_or_default()) {
        problems.push((0, "the text of the rule is missing".to_string()));
    }

    enum Part {
        Rule { in_code: bool },
        Scenario { line: usize, steps: usize },
        Unknown,
    }
    let mut part = Part::Rule { in_code: false };
    let missing_step = |part: &Part| match part {
        Part::Scenario { line, steps } if *steps < STEPS.len() => Some((
            *line,
            format!("the scenario has no `**{}**`", STEPS[*steps]),
        )),
        _ => None,
    };

    let mut lines = text.lines().enumerate().peekable();
    while let Some((number, line)) = lines.next() {
        if let Part::Rule { in_code } = &mut part {
            if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
                *in_code = !*in_code;
            }
            if *in_code {
                continue;
            }
        }
        if is_heading(line) {
            problems.extend(missing_step(&part));
            part = match line.strip_prefix("## Scenario:") {
                Some(title) => {
                    if title.trim().is_empty() {
                        problems.push((number, "the scenario has no title".to_string()));
                    }
                    Part::Scenario {
                        line: number,
                        steps: 0,
                    }
                }
                None => {
                    problems.push((
                        number,
                        format!("the heading `{line}` is not allowed, only `## Scenario: <title>`"),
                    ));
                    Part::Unknown
                }
            };
        } else if let Part::Scenario { steps, .. } = &mut part
            && !line.trim().is_empty()
        {
            let mut whole = line.to_string();
            while let Some((_, next)) = lines.next_if(|(_, next)| continues_step(next)) {
                whole.push_str(next);
            }
            if let Err(reason) = step(&whole, steps) {
                problems.push((number, reason));
            }
        }
    }
    problems.extend(missing_step(&part));
    problems
}

fn is_heading(line: &str) -> bool {
    let rest = line.trim_start().trim_start_matches('#');
    let level = line.trim_start().len() - rest.len();
    (1..=6).contains(&level) && (rest.is_empty() || rest.starts_with([' ', '\t']))
}

fn continues_step(line: &str) -> bool {
    let text = line.trim_start();
    (line.starts_with("  ") || line.starts_with('\t'))
        && !text.is_empty()
        && !["- ", "* ", "+ "]
            .iter()
            .any(|marker| text.starts_with(marker))
        && !is_heading(line)
}

/// Checks one step of a scenario. `steps` counts how many of Given, When and Then are done.
fn step(line: &str, steps: &mut usize) -> Result<(), String> {
    let (word, text) = line
        .strip_prefix("- **")
        .and_then(|rest| rest.split_once("**"))
        .ok_or("only steps such as `- **Given** ...` are allowed in a scenario")?;
    if !(word == "And" && *steps > 0) {
        let expected = match *steps {
            0 => "`**Given**`".to_string(),
            3 => "`**And**`".to_string(),
            n => format!("`**{}**` or `**And**`", STEPS[n]),
        };
        let is_expected = STEPS.get(*steps) == Some(&word);
        // Goes on after the step that was probably meant, so that one mistake is reported once.
        *steps = match STEPS.iter().position(|s| *s == word) {
            Some(position) => position + 1,
            None => (*steps + 1).min(STEPS.len()),
        };
        if !is_expected {
            return Err(format!(
                "`**{word}**` is not allowed here, expected {expected}"
            ));
        }
    }
    if text.trim().is_empty() {
        return Err(format!("`**{word}**` has no text"));
    }
    Ok(())
}
