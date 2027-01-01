use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::str::FromStr;

use serde::Deserialize;

use crate::change::Change;
use crate::project::Project;
use crate::requirement::{Header, Id, Prefix, Requirement, State, parse_yaml, refers_to};
use crate::{AddArgs, CreateArgs, Output, related, render_related, render_short};

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Judgement {
    Compatible,
    Unrelated,
    Duplicate,
    Contradicts,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: Id,
    judgement: Option<Judgement>,
    reason: Option<String>,
}

const GUIDE: &str = "\
# For every rule below, first think of a concrete case in which both the draft and the rule apply, and work out what each
# of them demands in it. Then judge the rule and run the same command again with `--review` and this file.
#   compatible   both demands can be met in that case, with both rules exactly as they are written, or the draft names the
#                rule in `exception_to` as an exception the user wants; the reason names the case and what each of the two
#                demands, such as \"Ben extends a loan nobody has reserved: the draft allows it, the rule only forbids it for
#                reserved books\"
#   unrelated    there is no such case, the two can never concern the same situation, needs no reason; in doubt it is
#                compatible
#   duplicate    this rule says the same already, with a reason
#   contradicts  there is a case in which both demands cannot be met, even if it is a rare one, or they fit only if one of
#                the two is read in a certain way or adapted, such as a list that lacks what the draft adds; the reason
#                names it; this is a question for the user
";

pub fn create(project: &Project, args: &CreateArgs) -> Result<Output, String> {
    let draft = read(project, args)?;
    if !draft.rule.header.replaces.is_empty() {
        return Err(format!(
            "{}: the draft has `replaces`, use `reqmd replace` for it",
            args.draft.display()
        ));
    }
    write_if_judged(project, args, &draft, None)
}

/// How many of the closest rules `add` wants to be judged.
const TO_JUDGE: usize = 3;

/// A reason why a rule and the new one can both hold, written as `FR-LOAN-03: reason`.
#[derive(Clone)]
pub struct Judged {
    id: Id,
    reason: String,
}

impl FromStr for Judged {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let (id, reason) = text
            .split_once(':')
            .ok_or("expected a form like `FR-LOAN-12: <reason>`")?;
        Ok(Judged {
            id: id.trim().parse()?,
            reason: reason.trim().to_string(),
        })
    }
}

/// Writes a rule that is given in the options instead of a file.
pub fn add(project: &Project, args: &AddArgs) -> Result<Output, String> {
    const SHOWN: &str = "the new rule";
    let draft = parse(project, &args.prefix, SHOWN, content(args))?;
    refuse_irreplaceable(project, SHOWN, &args.replaces)?;
    let change = prepare(project, SHOWN, &draft, args.reason.as_deref())?;

    // The same search as in `related --text`, which has shown these rules before.
    let no_fields = Header::default();
    let related = related::find(
        project,
        None,
        &no_fields,
        &args.text,
        &args.search_words,
        &args.replaces,
        related::SHORT,
    );
    let is_judged = |rule: &Requirement| {
        let mut judged = args.judged.iter();
        judged.any(|j| j.id == rule.id && !j.reason.is_empty())
    };
    let closest = related.matches.iter().chain(&related.neighbours);
    let missing: Vec<&Requirement> = closest
        .take(TO_JUDGE)
        .copied()
        .filter(|rule| !is_judged(rule))
        .collect();
    if !missing.is_empty() {
        return Ok(Output {
            text: missing.iter().map(|rule| render_short(rule)).collect(),
            problems: vec![
                "nothing written, add `--judged \"<ID>: <reason>\"` for each rule above, or ask the user if it cannot hold together with the new one"
                    .to_string(),
            ],
        });
    }
    let text = write(change, &draft)? + "the rule is valid, nothing else to do\n";
    Ok(Output {
        text,
        problems: Vec::new(),
    })
}

fn content(args: &AddArgs) -> String {
    let plain = format!("title: {}", args.title);
    let is_plain = parse_yaml::<BTreeMap<String, String>>(&plain)
        .is_ok_and(|fields| fields.get("title") == Some(&args.title));
    let title = if is_plain {
        plain
    } else {
        format!("title: '{}'", args.title.replace('\'', "''"))
    };
    let mut fields = format!("{title}\nstate: {}\n", args.state);
    let list = |ids: &[Id]| ids.iter().map(Id::to_string).collect::<Vec<_>>().join(", ");
    if !args.exception_to.is_empty() {
        fields += &format!(
            "relations:\n  exception_to: [{}]\n",
            list(&args.exception_to)
        );
    }
    if !args.replaces.is_empty() {
        fields += &format!("replaces: [{}]\n", list(&args.replaces));
    }
    let scenarios: String = args.scenario.iter().map(|s| scenario(s)).collect();
    format!("---\n{fields}---\n{}\n{scenarios}", args.text.trim())
}

/// Turns a title and lines such as `Given Ben has borrowed a book` into the form of the files. Other lines stay as they
/// are, so that the check of the format reports them.
fn scenario(lines: &str) -> String {
    let mut lines = lines.lines().map(str::trim).filter(|line| !line.is_empty());
    let mut text = format!("\n## Scenario: {}\n", lines.next().unwrap_or_default());
    for line in lines {
        text += &match line.split_once(' ') {
            Some((word @ ("Given" | "When" | "Then" | "And"), step)) => {
                format!("- **{word}** {step}\n")
            }
            _ => format!("{line}\n"),
        };
    }
    text
}

pub fn replace(
    project: &Project,
    args: &CreateArgs,
    reason: Option<&str>,
) -> Result<Output, String> {
    let draft = read(project, args)?;
    let shown = args.draft.display();
    let replaces = &draft.rule.header.replaces;
    if replaces.is_empty() {
        return Err(format!(
            "{shown}: the draft has to name the old rules in `replaces`"
        ));
    }
    refuse_irreplaceable(project, &shown.to_string(), replaces)?;
    write_if_judged(project, args, &draft, reason)
}

fn refuse_irreplaceable(project: &Project, shown: &str, replaces: &[Id]) -> Result<(), String> {
    for old in project
        .requirements
        .iter()
        .filter(|r| replaces.contains(&r.id))
    {
        let state = old.header.state;
        if state == State::Retiring {
            return Err(format!(
                "{shown}: {id} is `{state}`, set it back to `active` first with `reqmd activate {id}`",
                id = old.id
            ));
        }
        if matches!(state, State::Retired | State::Discarded) {
            return Err(format!(
                "{shown}: {} is `{state}` and cannot be replaced",
                old.id
            ));
        }
    }
    Ok(())
}

struct Draft {
    content: String,
    /// The rule with the ID and the path that it gets.
    rule: Requirement,
}

fn read(project: &Project, args: &CreateArgs) -> Result<Draft, String> {
    let shown = args.draft.display();
    let content = fs::read_to_string(&args.draft).map_err(|e| format!("{shown}: {e}"))?;
    parse(project, &args.prefix, &shown.to_string(), content)
}

/// `shown` names the draft in messages.
fn parse(
    project: &Project,
    prefix: &Prefix,
    shown: &str,
    content: String,
) -> Result<Draft, String> {
    let id = prefix.next_id(project.requirements.iter().map(|r| &r.id));
    let path = Path::new(&project.config_path)
        .with_file_name(id.kind())
        .join(format!("{id}.md"));
    let rule = Requirement::parse(id, &path.display().to_string(), &content)
        .map_err(|e| format!("{shown}: {e}"))?;
    let state = rule.header.state;
    if !matches!(state, State::Planned | State::Active) {
        return Err(format!(
            "{shown}: a new rule is `planned` or `active`, not `{state}`"
        ));
    }
    Ok(Draft { content, rule })
}

fn write_if_judged(
    project: &Project,
    args: &CreateArgs,
    draft: &Draft,
    reason: Option<&str>,
) -> Result<Output, String> {
    let change = prepare(project, &args.draft.display().to_string(), draft, reason)?;

    let header = &draft.rule.header;
    let related = related::find(
        project,
        None,
        header,
        &draft.rule.text,
        &args.search_words,
        &header.replaces,
        related::FULL,
    );
    let to_judge: Vec<&Requirement> = related
        .matches
        .iter()
        .chain(&related.neighbours)
        .copied()
        .collect();
    let problems = match &args.review {
        Some(list) => obstacles(list, &draft.rule, &to_judge)?,
        None if to_judge.is_empty() => Vec::new(),
        None => {
            let list = args.draft.with_extension("review.yaml");
            write_list(&list, &to_judge)?;
            return Ok(Output {
                text: render_related(project, &related),
                problems: vec![format!(
                    "nothing written yet, judge the {} rule(s) in {list} and run the same command with `--review {list}`",
                    to_judge.len(),
                    list = list.display()
                )],
            });
        }
    };
    if !problems.is_empty() {
        return Ok(Output {
            text: "nothing written\n".to_string(),
            problems,
        });
    }
    let text = write(change, draft)?;
    Ok(Output {
        text,
        problems: Vec::new(),
    })
}

fn write_list(path: &Path, to_judge: &[&Requirement]) -> Result<(), String> {
    let shown = path.display();
    if path.exists() {
        return Err(format!(
            "{shown} exists already, pass it with `--review {shown}` or delete it to start again"
        ));
    }
    let mut list = GUIDE.to_string();
    for Requirement { id, header, .. } in to_judge {
        let title = header
            .title
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        list += &format!("\n# {id}  {title}\n- id: {id}\n  judgement:\n  reason:\n");
    }
    write_new(path, &list)
}

/// Returns everything in the list that forbids to write the rule.
fn obstacles(
    path: &Path,
    draft: &Requirement,
    to_judge: &[&Requirement],
) -> Result<Vec<String>, String> {
    let shown = path.display();
    let yaml = fs::read_to_string(path).map_err(|e| format!("{shown}: {e}"))?;
    let entries: Vec<Entry> = parse_yaml(&yaml).map_err(|e| format!("{shown}: {e}"))?;
    let mut problems = Vec::new();
    for Requirement { id, .. } in to_judge {
        let mut judged = entries.iter().filter(|e| e.id == *id).peekable();
        if judged.peek().is_none() {
            problems.push(format!(
                "{shown}: {id} is missing, read it with `reqmd show {id}` and add it with a judgement"
            ));
        }
        for entry in judged {
            let has_reason = entry.reason.as_ref().is_some_and(|r| !r.trim().is_empty());
            let problem = match entry.judgement {
                None => "is not judged",
                Some(Judgement::Unrelated) if refers_to(&draft.header, &draft.text, id) => {
                    "cannot be `unrelated`, as the draft refers to it"
                }
                Some(Judgement::Unrelated) => continue,
                Some(_) if !has_reason => "needs a reason for its judgement",
                Some(Judgement::Compatible) => continue,
                Some(Judgement::Duplicate) => {
                    "says the same already, refer to it instead of writing the rule again"
                }
                Some(Judgement::Contradicts) => {
                    "contradicts the draft, let the user decide which of the two holds"
                }
            };
            problems.push(format!("{shown}: {id} {problem}"));
        }
    }
    Ok(problems)
}

/// Checks everything that is written besides the new rule and the new rule itself.
fn prepare(
    project: &Project,
    shown: &str,
    draft: &Draft,
    reason: Option<&str>,
) -> Result<Change, String> {
    let new = &draft.rule;
    let mut change = Change::new(project)?;
    change.after.requirements.push(new.clone());
    change.after.requirements.sort_by(|a, b| a.id.cmp(&b.id));
    change.replace_due(&new.header.replaces, reason, "--reason")?;
    let problems = change.problems(&new.path);
    if !problems.is_empty() {
        let lines: Vec<String> = problems.iter().map(|p| format!("{shown}{p}")).collect();
        return Err(lines.join("\n"));
    }
    Ok(change)
}

/// Returns what was done.
fn write(change: Change, draft: &Draft) -> Result<String, String> {
    let Requirement { id, path, .. } = &draft.rule;
    if let Some(folder) = Path::new(path).parent() {
        fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    write_new(Path::new(path), &draft.content)?;
    let mut lines = vec![format!("created {id}: {path}")];
    lines.extend(change.write()?);
    Ok(lines.join("\n") + "\n")
}

/// Never overwrites a file.
pub fn write_new(path: &Path, content: &str) -> Result<(), String> {
    fs::File::create_new(path)
        .and_then(|mut file| file.write_all(content.as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}
