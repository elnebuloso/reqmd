use std::fs;
use std::io::Write;
use std::path::Path;

use serde::Deserialize;

use crate::project::Project;
use crate::requirement::{Header, Id, Requirement, State, parse_yaml, with_state};
use crate::{CreateArgs, Output, check, related, render_related};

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
#   compatible   both demands can be met in that case; the reason names the case and what each of the two demands, such as
#                \"Ben extends a loan nobody has reserved: the draft allows it, the rule only forbids it for reserved books\"
#   unrelated    there is no such case, the two can never concern the same situation, needs no reason; in doubt it is
#                compatible
#   duplicate    this rule says the same already, with a reason
#   contradicts  there is a case in which both demands cannot be met, even if it is a rare one; the reason names it; this is
#                a question for the user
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
    for old in project
        .requirements
        .iter()
        .filter(|r| replaces.contains(&r.id))
    {
        let state = old.header.state;
        if matches!(state, State::Retired | State::Discarded) {
            return Err(format!(
                "{shown}: {} is `{state}` and cannot be replaced",
                old.id
            ));
        }
    }
    write_if_judged(project, args, &draft, reason)
}

struct Draft {
    content: String,
    /// The rule with the ID and the path that it gets.
    rule: Requirement,
}

fn read(project: &Project, args: &CreateArgs) -> Result<Draft, String> {
    let shown = args.draft.display();
    // A match or a number that is taken could hide in a file that cannot be read.
    if !project.unreadable.is_empty() {
        return Err(format!(
            "nothing written, these files have to be readable first:\n{}",
            project.unreadable.join("\n")
        ));
    }
    let content = fs::read_to_string(&args.draft).map_err(|e| format!("{shown}: {e}"))?;
    let id = args
        .prefix
        .next_id(project.requirements.iter().map(|r| &r.id));
    let path = Path::new(&project.config_path)
        .with_file_name(id.kind())
        .join(format!("{id}.md"));
    let rule = Requirement::parse(id, &path.display().to_string(), &content)
        .map_err(|e| format!("{shown}: {e}"))?;
    let state = rule.header.state;
    if state.no_longer_holds() {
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
    let change = Change::prepare(project, args, draft, reason)?;

    let header = &draft.rule.header;
    let related = related::find(project, None, header, &draft.rule.text, &header.replaces);
    let to_judge: Vec<&Requirement> = related
        .matches
        .iter()
        .chain(&related.neighbours)
        .copied()
        .collect();
    let problems = match &args.review {
        Some(list) => obstacles(list, header, &to_judge)?,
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
    let text = change.write(draft)?;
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
    draft: &Header,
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
                Some(Judgement::Unrelated) if draft.links().any(|link| link == id) => {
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

/// What is written besides the new rule, checked before anything is.
struct Change {
    /// Path and new content of each rule that becomes `replaced`.
    replaced: Vec<(String, String)>,
    notes: Vec<String>,
}

impl Change {
    fn prepare(
        project: &Project,
        args: &CreateArgs,
        draft: &Draft,
        reason: Option<&str>,
    ) -> Result<Self, String> {
        let shown = args.draft.display();
        let new = &draft.rule;
        let mut after = project.clone();
        after.requirements.push(new.clone());
        after.requirements.sort_by(|a, b| a.id.cmp(&b.id));

        let mut replaced = Vec::new();
        let mut notes = Vec::new();
        let mut due = Vec::new();
        for old in project
            .requirements
            .iter()
            .filter(|r| new.header.replaces.contains(&r.id) && r.header.state != State::Replaced)
        {
            let Requirement { id, path, .. } = old;
            if check::due_successor(&after, old).is_none() {
                notes.push(format!(
                    "{id} stays `active` until all rules that take its place are `active`"
                ));
                continue;
            }
            let reason = reason
                .map(str::trim)
                .filter(|r| !r.is_empty())
                .ok_or(format!(
                    "{id} becomes `replaced` right away, say why with `--reason`"
                ))?;
            let content = fs::read_to_string(path)
                .map_err(|e| e.to_string())
                .and_then(|content| with_state(&content, State::Replaced, reason))
                .map_err(|e| format!("{path}: {e}"))?;
            replaced.push((path.clone(), content));
            notes.push(format!("{id} is now `replaced`"));
            due.push(id);
        }
        for rule in &mut after.requirements {
            if due.contains(&&rule.id) {
                rule.header.state = State::Replaced;
            }
        }

        let problems: Vec<String> = check::run(&after)
            .iter()
            .filter_map(|problem| problem.strip_prefix(&new.path))
            .map(|rest| format!("{shown}{rest}"))
            .collect();
        if !problems.is_empty() {
            return Err(problems.join("\n"));
        }

        for rule in &after.requirements {
            let relations = &rule.header.relations;
            for id in relations.exception_to.iter().chain(&relations.uses) {
                if due.contains(&id) && !rule.header.state.no_longer_holds() {
                    notes.push(format!(
                        "{} still refers to {id}, point it to the new rule or remove the link",
                        rule.id
                    ));
                }
            }
        }
        Ok(Change { replaced, notes })
    }

    /// Returns what was done.
    fn write(self, draft: &Draft) -> Result<String, String> {
        let Requirement { id, path, .. } = &draft.rule;
        if let Some(folder) = Path::new(path).parent() {
            fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        }
        write_new(Path::new(path), &draft.content)?;
        for (path, content) in &self.replaced {
            fs::write(path, content).map_err(|e| format!("{path}: {e}"))?;
        }
        let mut lines = vec![format!("created {id}: {path}")];
        lines.extend(self.notes);
        Ok(lines.join("\n") + "\n")
    }
}

/// Never overwrites a file.
fn write_new(path: &Path, content: &str) -> Result<(), String> {
    fs::File::create_new(path)
        .and_then(|mut file| file.write_all(content.as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}
