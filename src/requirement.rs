use std::fmt;
use std::path::Path;
use std::str::FromStr;

use clap::ValueEnum;
use serde::Deserialize;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Planned,
    Active,
    Replaced,
    Retired,
    Discarded,
}

impl State {
    pub fn no_longer_holds(self) -> bool {
        !matches!(self, State::Planned | State::Active)
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.pad(match self {
            State::Planned => "planned",
            State::Active => "active",
            State::Replaced => "replaced",
            State::Retired => "retired",
            State::Discarded => "discarded",
        })
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relations {
    #[serde(default)]
    pub exception_to: Vec<Id>,
    #[serde(default)]
    pub uses: Vec<Id>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    pub title: String,
    pub state: State,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub relations: Relations,
    pub reason: Option<String>,
    #[serde(default)]
    pub replaces: Vec<Id>,
}

impl Header {
    /// All rules this one names, whatever the relation.
    pub fn links(&self) -> impl Iterator<Item = &Id> {
        let Relations { exception_to, uses } = &self.relations;
        exception_to.iter().chain(uses).chain(&self.replaces)
    }
}

#[derive(Debug)]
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

    fn parse(id: Id, path: &str, content: &str) -> Result<Self, String> {
        let (header, text, text_line) = parse_content(content)?;
        Ok(Requirement {
            id,
            path: path.to_string(),
            header,
            text,
            text_line,
        })
    }
}

/// Reads the fields and the text of a file that has no ID yet.
pub fn read_draft(path: &Path) -> Result<(Header, String), String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (header, text, _) = parse_content(&content)?;
    Ok((header, text))
}

/// Returns the fields, the text and the line on which the text starts.
fn parse_content(content: &str) -> Result<(Header, String, usize), String> {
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

pub fn parse_yaml<T: serde::de::DeserializeOwned>(yaml: &str) -> Result<T, String> {
    serde_saphyr::from_str(yaml).map_err(|e| e.without_snippet().to_string())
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
