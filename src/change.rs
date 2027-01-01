use std::fs;

use crate::project::Project;
use crate::requirement::{Id, Requirement, State, ids_in, with_state};
use crate::{Output, check};

/// Changes to existing rules, collected and checked before anything is written.
pub struct Change {
    /// The project as it will be.
    pub after: Project,
    /// Path and new content.
    files: Vec<(String, String)>,
    /// Rules that no longer hold because of this change.
    gone: Vec<Id>,
    notes: Vec<String>,
}

impl Change {
    /// Refuses a project with unreadable files, as a related rule or a number that is taken could hide in them.
    pub fn new(project: &Project) -> Result<Self, String> {
        if !project.unreadable.is_empty() {
            return Err(format!(
                "nothing written, these files have to be readable first:\n{}",
                project.unreadable.join("\n")
            ));
        }
        Ok(Change {
            after: project.clone(),
            files: Vec::new(),
            gone: Vec::new(),
            notes: Vec::new(),
        })
    }

    fn set_state(&mut self, id: &Id, state: State, reason: Option<&str>) -> Result<(), String> {
        let rules = &mut self.after.requirements;
        let Some(rule) = rules.iter_mut().find(|r| r.id == *id) else {
            return Err(format!("{id} not found"));
        };
        let path = &rule.path;
        let content = fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|content| with_state(&content, state, reason))
            .map_err(|e| format!("{path}: {e}"))?;
        self.files.push((path.clone(), content));
        rule.header.state = state;
        rule.header.reason = reason.map(str::to_string);
        if state.no_longer_holds() {
            self.gone.push(id.clone());
        }
        self.notes.push(format!("{id} is now `{state}`"));
        Ok(())
    }

    /// Sets each of the `old` rules to `replaced` for which the time has come. `option` is where the reason comes from.
    pub fn replace_due(
        &mut self,
        old: &[Id],
        reason: Option<&str>,
        option: &str,
    ) -> Result<(), String> {
        let mut due = Vec::new();
        for rule in &self.after.requirements {
            let Requirement { id, header, .. } = rule;
            if !old.contains(id) {
                continue;
            }
            let has_successor = self.after.requirements.iter().any(|r| {
                r.header.replaces.contains(id)
                    && !matches!(r.header.state, State::Discarded | State::Retired)
            });
            let state = header.state;
            if !has_successor {
                self.notes.push(format!(
                    "{id} is `{state}`, but no rule takes its place any more"
                ));
            } else if state.no_longer_holds() {
                continue;
            } else if check::due_successor(&self.after, rule).is_some() {
                due.push(id.clone());
            } else {
                self.notes.push(format!(
                    "{id} stays `{state}` until all rules that take its place are `active`"
                ));
            }
        }
        if due.is_empty() && reason.is_some() {
            self.notes.push(format!(
                "`{option}` was not used, no rule became `replaced`"
            ));
        }
        for id in &due {
            let reason = given(reason).ok_or(format!(
                "{id} becomes `replaced` right away, say why with `{option}`"
            ))?;
            self.set_state(id, State::Replaced, Some(reason))?;
        }
        Ok(())
    }

    /// What `check` would report about the rule with this path, without the path.
    pub fn problems(&self, path: &str) -> Vec<String> {
        check::run(&self.after)
            .iter()
            .filter_map(|problem| problem.strip_prefix(path))
            .map(str::to_string)
            .collect()
    }

    /// Returns what was done and which rules have to be adapted.
    pub fn write(mut self) -> Result<Vec<String>, String> {
        for (path, content) in &self.files {
            fs::write(path, content).map_err(|e| format!("{path}: {e}"))?;
        }
        for rule in &self.after.requirements {
            let relations = &rule.header.relations;
            let mentions = rule.mentions();
            let fields = rule.field_mentions();
            for id in &self.gone {
                let is_named = relations.exception_to.contains(id)
                    || relations.uses.contains(id)
                    || mentions.iter().any(|(_, mentioned)| mentioned == id)
                    || fields.iter().any(|(_, mentioned)| mentioned == id);
                if is_named && !rule.header.state.no_longer_holds() {
                    self.notes.push(format!(
                        "{} still refers to {id}, point it to another rule or remove the link",
                        rule.id
                    ));
                }
            }
        }
        let config = &self.after.config;
        let sentences = [&config.kinds, &config.domains, &config.tags];
        for id in &self.gone {
            let mut named = sentences.iter().flat_map(|s| s.values());
            if named.any(|sentence| ids_in(sentence).any(|named| named == *id)) {
                self.notes.push(format!(
                    "{} still refers to {id}, point it to another rule or remove the ID",
                    self.after.config_path
                ));
            }
        }
        Ok(self.notes)
    }
}

pub fn activate(project: &Project, id: &Id, reason: Option<&str>) -> Result<Output, String> {
    let mut change = Change::new(project)?;
    let rule = find(project, id, &[State::Planned, State::Retiring])?;
    change.set_state(id, State::Active, None)?;
    change.replace_due(&rule.header.replaces, reason, "--reason")?;
    finish(change, rule)
}

/// Keeps the reason of a rule that is `retiring` if no other is given.
pub fn retire(
    project: &Project,
    id: &Id,
    reason: Option<&str>,
    later: bool,
) -> Result<Output, String> {
    let mut change = Change::new(project)?;
    let (from, to): (&[State], State) = if later {
        (&[State::Active], State::Retiring)
    } else {
        (&[State::Active, State::Retiring], State::Retired)
    };
    let rule = find(project, id, from)?;
    let reason = reason.or(rule.header.reason.as_deref());
    change.set_state(id, to, Some(needed(reason.unwrap_or_default())?))?;
    finish(change, rule)
}

pub fn discard(
    project: &Project,
    id: &Id,
    reason: &str,
    replaced_reason: Option<&str>,
) -> Result<Output, String> {
    let mut change = Change::new(project)?;
    let rule = find(project, id, &[State::Planned])?;
    change.set_state(id, State::Discarded, Some(needed(reason)?))?;
    change.replace_due(&rule.header.replaces, replaced_reason, "--replaced-reason")?;
    finish(change, rule)
}

fn find<'a>(project: &'a Project, id: &Id, expected: &[State]) -> Result<&'a Requirement, String> {
    let found: Vec<_> = project
        .requirements
        .iter()
        .filter(|r| r.id == *id)
        .collect();
    let [rule] = found[..] else {
        return Err(match found.first() {
            None => format!("{id} not found"),
            Some(_) => format!("{id} is the ID of several files, see `reqmd check`"),
        });
    };
    let state = rule.header.state;
    if !expected.contains(&state) {
        let expected: Vec<String> = expected.iter().map(|s| format!("`{s}`")).collect();
        return Err(format!(
            "{id} is `{state}`, this is only possible for a rule that is {}",
            expected.join(" or ")
        ));
    }
    Ok(rule)
}

fn needed(reason: &str) -> Result<&str, String> {
    given(Some(reason)).ok_or("the reason is missing, say why with `--reason`".to_string())
}

fn given(reason: Option<&str>) -> Option<&str> {
    reason.map(str::trim).filter(|r| !r.is_empty())
}

fn finish(change: Change, rule: &Requirement) -> Result<Output, String> {
    let problems = change.problems(&rule.path);
    if !problems.is_empty() {
        let lines: Vec<String> = problems
            .iter()
            .map(|problem| format!("{}{problem}", rule.path))
            .collect();
        return Err(format!("nothing written\n{}", lines.join("\n")));
    }
    Ok(Output {
        text: change.write()?.join("\n") + "\n",
        problems: Vec::new(),
    })
}
