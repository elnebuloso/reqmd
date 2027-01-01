use std::fmt;
use std::path::Path;
use std::str::FromStr;

use clap::ValueEnum;
use serde::{Deserialize, Deserializer};
use serde_saphyr::granit_parser::{Event, Parser};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct Id {
    kind: String,
    domain: String,
    number: u32,
}

impl Id {
    pub fn kind(&self) -> String {
        self.kind.to_lowercase()
    }

    pub fn domain(&self) -> String {
        self.domain.to_lowercase()
    }

    pub fn is_in_domain(&self, domain: &str) -> bool {
        self.domain.eq_ignore_ascii_case(domain)
    }
}

impl FromStr for Id {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let is_name = |part: &str| {
            part.starts_with(|c: char| c.is_ascii_uppercase())
                && part
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        };
        let parts: Vec<&str> = text.split('-').collect();
        if let [kind, domain, number] = parts[..]
            && is_name(kind)
            && is_name(domain)
            && number.chars().all(|c| c.is_ascii_digit())
            && let Ok(number) = number.parse()
        {
            return Ok(Id {
                kind: kind.to_string(),
                domain: domain.to_string(),
                number,
            });
        }
        Err(format!(
            "`{text}` is not an ID, expected a form like `FR-LOAN-12`"
        ))
    }
}

impl TryFrom<String> for Id {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        text.parse()
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}-{}-{:02}", self.kind, self.domain, self.number)
    }
}

/// The part of an ID before the number, such as `FR-LOAN`.
#[derive(Clone, Debug)]
pub struct Prefix(Id);

impl Prefix {
    pub fn next_id<'a>(&self, used: impl Iterator<Item = &'a Id>) -> Id {
        let Prefix(Id { kind, domain, .. }) = self;
        let highest = used
            .filter(|id| id.kind == *kind && id.domain == *domain)
            .map(|id| id.number)
            .max();
        Id {
            number: highest.unwrap_or(0) + 1,
            ..self.0.clone()
        }
    }
}

impl FromStr for Prefix {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let id = format!("{text}-0").parse();
        id.map(Prefix).map_err(|_| {
            format!("`{text}` is not the start of an ID, expected a form like `FR-LOAN`")
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Planned,
    Active,
    Retiring,
    Replaced,
    Retired,
    Discarded,
}

impl State {
    pub fn no_longer_holds(self) -> bool {
        !matches!(self, State::Planned | State::Active | State::Retiring)
    }

    pub fn needs_reason(self) -> bool {
        self == State::Retiring || self.no_longer_holds()
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.pad(match self {
            State::Planned => "planned",
            State::Active => "active",
            State::Retiring => "retiring",
            State::Replaced => "replaced",
            State::Retired => "retired",
            State::Discarded => "discarded",
        })
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relations {
    #[serde(default)]
    pub exception_to: Vec<Id>,
    #[serde(default)]
    pub uses: Vec<Id>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    pub title: String,
    pub state: State,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub relations: Relations,
    /// Why the rule exists, unlike `reason`, which says why it no longer holds.
    #[serde(default, deserialize_with = "empty_without_value")]
    pub rationale: Option<String>,
    #[serde(default, deserialize_with = "empty_without_value")]
    pub reason: Option<String>,
    #[serde(default)]
    pub replaces: Vec<Id>,
}

/// Keeps a field without a value apart from a missing one, so that `check` can report it.
fn empty_without_value<'de, D: Deserializer<'de>>(field: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(field).map(|value| Some(value.unwrap_or_default()))
}

impl Header {
    /// All rules this one names, whatever the relation.
    pub fn links(&self) -> impl Iterator<Item = &Id> {
        let Relations { exception_to, uses } = &self.relations;
        exception_to.iter().chain(uses).chain(&self.replaces)
    }
}

#[derive(Clone, Debug)]
pub struct Requirement {
    pub id: Id,
    pub path: String,
    pub header: Header,
    pub text: String,
    /// Line of the file on which the text starts.
    pub text_line: usize,
}

impl Requirement {
    /// `shown_path` is the path to name in messages.
    pub fn read(path: &Path, shown_path: &str) -> Result<Self, String> {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let id = name.parse()?;
        let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::parse(id, shown_path, &content)
    }

    pub fn parse(id: Id, path: &str, content: &str) -> Result<Self, String> {
        let (header, text, text_line) = parse_content(content)?;
        Ok(Requirement {
            id,
            path: path.to_string(),
            header,
            text,
            text_line,
        })
    }

    /// Other rules named in the text, each with its line counted from the start of the text. Those in `replaces` are
    /// left out, as a rule may explain what it replaces.
    pub fn mentions(&self) -> Vec<(usize, Id)> {
        self.others_in(&self.text)
    }

    /// Other rules named in the title and the rationale, except those in `replaces`.
    pub fn field_mentions(&self) -> Vec<(&'static str, Id)> {
        let rationale = self.header.rationale.as_deref().unwrap_or_default();
        [
            ("title", self.header.title.as_str()),
            ("rationale", rationale),
        ]
        .into_iter()
        .flat_map(|(field, text)| {
            let others = self.others_in(text).into_iter();
            others.map(move |(_, id)| (field, id))
        })
        .collect()
    }

    /// The text up to the first heading, on one line.
    pub fn rule(&self) -> String {
        let rule = self.text.split("\n## ").next().unwrap_or_default();
        rule.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn others_in(&self, text: &str) -> Vec<(usize, Id)> {
        let lines = text.lines().enumerate();
        let mut found: Vec<(usize, Id)> = lines
            .flat_map(|(number, line)| ids_in(line).map(move |id| (number, id)))
            .collect();
        found.retain(|(_, id)| *id != self.id && !self.header.replaces.contains(id));
        found.sort();
        found.dedup();
        found
    }
}

pub fn ids_in(text: &str) -> impl Iterator<Item = Id> {
    words(text).filter_map(|word| word.parse().ok())
}

/// The parts of a text that could be an ID.
pub fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '-')
        .map(|word| word.trim_matches('-'))
}

/// Whether a rule with these fields and this text names `id` in either of them.
pub fn refers_to(header: &Header, text: &str, id: &Id) -> bool {
    header.links().any(|link| link == id) || ids_in(text).any(|named| named == *id)
}

/// Reads the fields and the text of a file that has no ID yet.
pub fn read_draft(path: &Path) -> Result<(Header, String), String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (header, text, _) = parse_content(&content)?;
    Ok((header, text))
}

/// Returns the fields, the text and the line on which the text starts.
fn parse_content(content: &str) -> Result<(Header, String, usize), String> {
    refuse_conflict(content)?;
    let content = content.replace("\r\n", "\n") + "\n";
    // The YAML keeps the line break after the opening `---`, so that line numbers in errors match the file.
    let (yaml, text) = content
        .strip_prefix("---")
        .filter(|rest| rest.starts_with('\n'))
        .ok_or("the file has to start with a line `---`")?
        .split_once("\n---\n")
        .ok_or("the closing line `---` after the fields is missing")?;
    let header = parse_yaml(yaml)?;
    refuse_comments(yaml)?;
    let blank = &text[..text.len() - text.trim_start().len()];
    let text_line = yaml.matches('\n').count() + blank.matches('\n').count() + 3;
    Ok((header, text.trim().to_string(), text_line))
}

/// Changes the state and the `reason` of a rule and keeps everything else in the file as it is.
pub fn with_state(content: &str, state: State, reason: Option<&str>) -> Result<String, String> {
    let content = without_reason(content);
    let line = content
        .split_inclusive('\n')
        .skip(1)
        .take_while(|line| line.trim_end() != "---")
        .find(|line| line.starts_with("state:"))
        .ok_or("no line starts with `state:`")?;
    let line_break = if line.ends_with("\r\n") { "\r\n" } else { "\n" };
    let mut fields = format!("state: {state}{line_break}");
    if let Some(reason) = reason {
        fields += &format!("reason: '{}'{line_break}", reason.replace('\'', "''"));
    }
    let start = line.as_ptr() as usize - content.as_ptr() as usize;
    let changed = format!(
        "{}{fields}{}",
        &content[..start],
        &content[start + line.len()..]
    );

    let (header, ..) = parse_content(&changed)?;
    if header.state != state || header.reason.as_deref() != reason {
        return Err(
            "the state and the reason cannot be written, the reason has to be one line".into(),
        );
    }
    Ok(changed)
}

fn without_reason(content: &str) -> String {
    let mut kept = String::new();
    let mut in_fields = true;
    let mut in_reason = false;
    for (number, line) in content.split_inclusive('\n').enumerate() {
        if number > 0 && line.trim_end() == "---" {
            in_fields = false;
        }
        // Indented and blank lines belong to the field above them.
        if !line.starts_with(char::is_whitespace) {
            in_reason = in_fields && line.starts_with("reason:");
        }
        if !in_reason {
            kept += line;
        }
    }
    kept
}

pub fn parse_yaml<T: serde::de::DeserializeOwned>(yaml: &str) -> Result<T, String> {
    serde_saphyr::from_str(yaml).map_err(|e| in_plain_words(&e.without_snippet().to_string()))
}

/// Rewords the messages of the YAML library that are meant for its Rust developers.
fn in_plain_words(message: &str) -> String {
    let duplicate = message
        .strip_prefix("duplicate mapping key: ")
        .and_then(|m| m.split_once(", set DuplicateKeyPolicy in Options if acceptable"));
    if let Some((key, place)) = duplicate {
        return format!("`{key}` is there twice{place}");
    }
    message
        .replace(
            "cannot deserialize null into string; use Option<String>",
            "a value is missing",
        )
        .replace(
            "expected mapping start",
            "expected entries such as `name: text`",
        )
        .replace(
            "expected sequence start",
            "expected a list such as `[one, two]`",
        )
        .replace(
            "mapping values are not allowed in this context",
            "put a value that contains `: ` in quotes",
        )
}

/// A conflict in the text of a rule would otherwise pass as its text.
pub fn refuse_conflict(content: &str) -> Result<(), String> {
    match content.lines().position(|l| l.starts_with("<<<<<<< ")) {
        Some(index) => Err(format!(
            "the merge conflict at line {} is not resolved",
            index + 1
        )),
        None => Ok(()),
    }
}

fn refuse_comments(yaml: &str) -> Result<(), String> {
    for event in Parser::new_from_str(yaml) {
        let (event, span) = event.map_err(|e| e.to_string())?;
        if matches!(event, Event::Comment { .. }) {
            return Err(format!(
                "everything after ` #` is lost as a comment, put the value in quotes at line {}",
                span.start.line()
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> Id {
        text.parse().unwrap()
    }

    fn parse(content: &str) -> Result<Requirement, String> {
        Requirement::parse(id("FR-LOAN-12"), "FR-LOAN-12.md", content)
    }

    #[test]
    fn leading_zeros_do_not_change_an_id() {
        assert_eq!(id("FR-LOAN-3"), id("FR-LOAN-03"));
        assert_eq!(id("FR-LOAN-3").to_string(), "FR-LOAN-03");
        assert_eq!(id("FR-LOAN-100").to_string(), "FR-LOAN-100");
    }

    #[test]
    fn ids_sort_by_number() {
        assert!(id("FR-LOAN-2") < id("FR-LOAN-10"));
    }

    #[test]
    fn the_next_id_counts_per_prefix_from_the_highest_number() {
        let used = ["FR-LOAN-02", "FR-LOAN-09", "FR-USER-30", "NFR-LOAN-40"].map(id);
        let next = |prefix: &str| prefix.parse::<Prefix>().unwrap().next_id(used.iter());
        assert_eq!(next("FR-LOAN"), id("FR-LOAN-10"));
        assert_eq!(next("NFR-USER"), id("NFR-USER-01"));
        for text in ["", "FR", "fr-loan", "FR-LOAN-12"] {
            assert!(text.parse::<Prefix>().is_err(), "{text}");
        }
    }

    #[test]
    fn a_new_state_changes_nothing_else_in_the_file() {
        let content = "---\r\ntitle: T\r\nstate: planned\r\ntags: [a]\r\n---\r\nstate: x\r\n";
        assert_eq!(
            with_state(content, State::Replaced, Some("It's #1: \"new\"")).unwrap(),
            "---\r\ntitle: T\r\nstate: replaced\r\nreason: 'It''s #1: \"new\"'\r\ntags: [a]\r\n---\r\nstate: x\r\n"
        );
    }

    #[test]
    fn a_state_that_holds_gets_no_reason() {
        let content = "---\nstate: planned\ntitle: T\n---\nRule.\n";
        assert_eq!(
            with_state(content, State::Active, None).unwrap(),
            "---\nstate: active\ntitle: T\n---\nRule.\n"
        );
    }

    #[test]
    fn an_old_reason_is_removed_with_all_its_lines() {
        let content = "---\ntitle: T\nreason: >-\n  One.\n\n  Two.\nstate: retiring\ntags: [a]\n---\nreason: x\n";
        assert_eq!(
            with_state(content, State::Active, None).unwrap(),
            "---\ntitle: T\nstate: active\ntags: [a]\n---\nreason: x\n"
        );
        assert_eq!(
            with_state(content, State::Retired, Some("R")).unwrap(),
            "---\ntitle: T\nstate: retired\nreason: 'R'\ntags: [a]\n---\nreason: x\n"
        );
    }

    #[test]
    fn a_state_that_cannot_be_changed_safely_is_refused() {
        let change = |content, reason| with_state(content, State::Replaced, Some(reason));
        let plain = "---\ntitle: T\nstate: active\n---\nRule.\n";
        assert!(change(plain, "two\nlines").is_err());
        assert!(change("---\n{title: T, state: active}\n---\nstate:\n", "R").is_err());
        assert!(change("---\ntitle: T\nstate:\n  active\n---\nRule.\n", "R").is_err());
    }

    #[test]
    fn malformed_ids_are_refused() {
        for text in [
            "",
            "FR-LOAN",
            "FR-LOAN-",
            "FR-LOAN-x",
            "FR-LOAN-+1",
            "fr-loan-12",
            "FR--12",
            "FR-LOAN-12-1",
            "FR-LOAN-99999999999",
        ] {
            assert!(text.parse::<Id>().is_err(), "{text}");
        }
    }

    #[test]
    fn reads_all_fields_and_the_text() {
        let r = parse(
            "---\ntitle: T\nstate: replaced\ntags: [a, b]\nrelations:\n  exception_to: [FR-LOAN-3]\n  uses: [NFR-USER-01]\nreason: R\nreplaces: [FR-LOAN-01]\n---\nRule.\n\n---\nMore.\n",
        )
        .unwrap();
        assert_eq!(r.header.title, "T");
        assert_eq!(r.header.state, State::Replaced);
        assert_eq!(r.header.tags, ["a", "b"]);
        assert_eq!(r.header.relations.exception_to, [id("FR-LOAN-03")]);
        assert_eq!(r.header.relations.uses, [id("NFR-USER-01")]);
        assert_eq!(r.header.reason.as_deref(), Some("R"));
        assert_eq!(r.header.replaces, [id("FR-LOAN-01")]);
        assert_eq!(r.text, "Rule.\n\n---\nMore.");
    }

    #[test]
    fn windows_line_endings_are_read() {
        let r = parse("---\r\ntitle: T\r\nstate: active\r\n---\r\nOne.\r\nTwo.\r\n").unwrap();
        assert_eq!(r.header.title, "T");
        assert_eq!(r.text, "One.\nTwo.");
    }

    #[test]
    fn missing_delimiters_are_reported() {
        assert!(parse("title: T\n").unwrap_err().contains("start"));
        assert!(
            parse("---\ntitle: T\nstate: active\n")
                .unwrap_err()
                .contains("closing")
        );
    }

    #[test]
    fn errors_name_the_line_in_the_file() {
        let error = parse("---\ntitle: T\nstate: active\ngoal: x\n---\nRule.\n").unwrap_err();
        assert!(
            error.contains("goal") && error.contains("line 4"),
            "{error}"
        );
    }

    #[test]
    fn text_cut_off_as_a_comment_is_refused() {
        let error =
            parse("---\nstate: active\ntitle: Desk #4 is closed\n---\nRule.\n").unwrap_err();
        assert!(error.contains("line 3"), "{error}");
        let quoted =
            parse("---\nstate: active\ntitle: \"Desk #4 is closed\"\n---\nRule.\n").unwrap();
        assert_eq!(quoted.header.title, "Desk #4 is closed");
    }

    #[test]
    fn knows_the_line_on_which_the_text_starts() {
        let content = "---\ntitle: T\nstate: active\n---\n\nRule.\n";
        assert_eq!(parse(content).unwrap().text_line, 6);
    }

    #[test]
    fn unknown_states_and_malformed_links_are_refused() {
        assert!(
            parse("---\ntitle: T\nstate: done\n---\nRule.\n")
                .unwrap_err()
                .contains("done")
        );
        assert!(
            parse("---\ntitle: T\nstate: active\nreplaces: [LOAN]\n---\nRule.\n")
                .unwrap_err()
                .contains("LOAN")
        );
    }
}
