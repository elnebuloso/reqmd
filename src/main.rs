mod browser;
mod change;
mod check;
mod create;
mod init;
mod project;
mod references;
mod related;
mod requirement;

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};

use create::Judged;
use project::Project;
use related::Related;
use requirement::{Header, Id, Prefix, Requirement, State, read_draft};

// The release build passes the version in, so no release has to change Cargo.toml.
const VERSION: &str = match option_env!("REQMD_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

#[derive(Parser)]
#[command(version = VERSION, about, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Explain to a coding agent how to work with requirements
    AgentInstructions,
    /// Set up requirements in this folder and point agents to them in AGENTS.md
    Init,
    /// Show the rules as a page in the browser, with search and filters, until Ctrl-C. Changes nothing
    Browser(browser::BrowserArgs),
    #[command(flatten)]
    Project(ProjectCommand),
}

/// Commands that need a project.
#[derive(Subcommand)]
enum ProjectCommand {
    /// A planned rule is built, or one that is `retiring` stays after all: set it to `active`
    Activate {
        id: Id,
        /// Why the old rule no longer holds, needed if this one was the last missing successor
        #[arg(long)]
        reason: Option<String>,
    },
    /// Report everything that violates the file format, and wrong IDs in the paths listed under `references`
    Check,
    /// Add a short rule in one step, once the 3 closest rules are judged
    Add(Box<AddArgs>),
    /// Add a rule, but only after every rule about the same thing was judged
    Create(CreateArgs),
    /// A planned rule will not be built: set it to `discarded`
    Discard {
        id: Id,
        /// Why the rule will not be built
        #[arg(long)]
        reason: String,
        /// Why the old rule no longer holds, needed if this one was the last missing successor
        #[arg(long)]
        replaced_reason: Option<String>,
    },
    /// List requirements, one line each
    List(ListArgs),
    /// Print the 20 rules in force that share the most telling words with a rule, and those linked to it or named in it
    Related {
        /// An ID such as FR-LOAN-12, or a file such as draft.md with a rule that has no ID yet
        #[arg(required_unless_present = "text", conflicts_with = "text")]
        rule: Option<String>,
        /// A new rule as text instead of a file, prints one line for each of the closest rules, up to 50
        #[arg(long)]
        text: Option<String>,
        /// Other names for the things in the rule, such as "voucher, cash, payout"
        #[arg(long, value_name = "WORDS", value_parser = search_words)]
        search_words: Option<String>,
    },
    /// Like create, for a draft that names the rules it takes the place of in `replaces`
    Replace {
        #[command(flatten)]
        args: CreateArgs,
        /// Why the old rules no longer hold, needed if they become `replaced` right away
        #[arg(long)]
        reason: Option<String>,
    },
    /// A rule no longer holds and has no successor: set it to `retired`
    Retire {
        id: Id,
        /// Why the rule no longer holds, not needed again if it is `retiring`
        #[arg(long)]
        reason: Option<String>,
        /// The rule still holds, but will be dropped: set it to `retiring`
        #[arg(long)]
        later: bool,
    },
    /// Print requirements in full, with their relations from both sides
    Show {
        /// One or several IDs such as FR-LOAN-12
        #[arg(required = true)]
        ids: Vec<Id>,
    },
}

#[derive(Args)]
struct ListArgs {
    /// Print each requirement in full
    #[arg(long)]
    full: bool,
    /// Only this domain
    #[arg(long)]
    domain: Option<String>,
    /// Only this state [default: planned and active]
    #[arg(long)]
    state: Option<State>,
    /// Only this tag
    #[arg(long)]
    tag: Option<String>,
}

#[derive(Args)]
struct AddArgs {
    /// Kind and domain of the new rule, such as FR-LOAN
    #[arg(long)]
    prefix: Prefix,
    /// What holds, in one short sentence
    #[arg(long)]
    title: String,
    /// The rule itself
    #[arg(long)]
    text: String,
    /// The same words as for `reqmd related --text`
    #[arg(long, value_name = "WORDS", value_parser = search_words)]
    search_words: String,
    /// Why one of the closest rules and the new one can both hold, such as "FR-LOAN-12: <reason>", repeat it for each
    #[arg(long, value_name = "ID: REASON")]
    judged: Vec<Judged>,
    /// A rule this one is an intended exception to, can be repeated
    #[arg(long, value_name = "ID")]
    exception_to: Vec<Id>,
    /// A rule this one takes the place of, can be repeated
    #[arg(long, value_name = "ID")]
    replaces: Vec<Id>,
    /// Why the replaced rules no longer hold, needed if they become `replaced` right away
    #[arg(long)]
    reason: Option<String>,
    /// An example: a title, then each step on a line of its own that starts with Given, When, Then or And, can be repeated
    #[arg(long, value_name = "LINES")]
    scenario: Vec<String>,
    /// `planned`, or `active` if it is built already
    #[arg(long, default_value = "planned")]
    state: State,
}

#[derive(Args)]
struct CreateArgs {
    /// File with the new rule in the usual format, outside of .reqmd
    draft: PathBuf,
    /// Kind and domain of the new rule, such as FR-LOAN
    #[arg(long)]
    prefix: Prefix,
    /// Other names for the things in the draft, only used to find related rules, such as "voucher, cash, payout"
    #[arg(long, value_name = "WORDS", value_parser = search_words)]
    search_words: String,
    /// The list with the judgements, which the first run without this option creates
    #[arg(long)]
    review: Option<PathBuf>,
}

fn search_words(words: &str) -> Result<String, String> {
    if !words.contains(char::is_alphanumeric) {
        return Err("name at least one word".to_string());
    }
    Ok(words.to_string())
}

struct Output {
    text: String,
    problems: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = std::env::current_dir()
        .map_err(|e| e.to_string())
        .and_then(|folder| run(cli.command, &folder));
    let Output { text, problems } = match result {
        Ok(output) => output,
        Err(problem) => Output {
            text: String::new(),
            problems: vec![problem],
        },
    };
    // A reader such as `head` may close the pipe early, that is no error.
    if let Err(e) = io::stdout().write_all(text.as_bytes())
        && e.kind() != io::ErrorKind::BrokenPipe
    {
        report(&format!("error: {e}"));
        return ExitCode::FAILURE;
    }
    for problem in &problems {
        report(&format!("error: {problem}"));
    }
    if problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn run(command: Command, folder: &Path) -> Result<Output, String> {
    match command {
        Command::AgentInstructions => Ok(Output {
            text: include_str!("agent-instructions.md").to_string(),
            problems: Vec::new(),
        }),
        Command::Init => init::init(folder),
        Command::Browser(args) => browser::run(&args, folder),
        Command::Project(command) => run_in_project(command, Project::load(folder)?),
    }
}

fn run_in_project(command: ProjectCommand, mut project: Project) -> Result<Output, String> {
    let mut output = match command {
        ProjectCommand::Activate { id, reason } => {
            change::activate(&project, &id, reason.as_deref())?
        }
        ProjectCommand::Add(args) => create::add(&project, &args)?,
        ProjectCommand::Check => check(&mut project),
        ProjectCommand::Create(args) => create::create(&project, &args)?,
        ProjectCommand::Discard {
            id,
            reason,
            replaced_reason,
        } => change::discard(&project, &id, &reason, replaced_reason.as_deref())?,
        ProjectCommand::List(args) => list(&project, &args)?,
        ProjectCommand::Related {
            rule,
            text,
            search_words,
        } => {
            let search_words = search_words.unwrap_or_default();
            match text {
                Some(text) => related_to_text(&project, &text, &search_words),
                None => related(&project, &rule.unwrap_or_default(), &search_words)?,
            }
        }
        ProjectCommand::Replace { args, reason } => {
            create::replace(&project, &args, reason.as_deref())?
        }
        ProjectCommand::Retire { id, reason, later } => {
            change::retire(&project, &id, reason.as_deref(), later)?
        }
        ProjectCommand::Show { ids } => show(&project, &ids),
    };
    output.problems.append(&mut project.unreadable);
    Ok(output)
}

// Unlike `eprintln!` this does not panic when the reader has closed the pipe.
fn report(message: &str) {
    let _ = writeln!(io::stderr(), "{message}");
}

fn check(project: &mut Project) -> Output {
    let count = project.requirements.len() + project.unreadable.len();
    let mut found = std::mem::take(&mut project.unreadable);
    found.append(&mut check::run(project));
    found.append(&mut references::run(project));
    if found.is_empty() {
        return Output {
            text: format!("no problems in {count} requirement(s)\n"),
            problems: Vec::new(),
        };
    }
    Output {
        text: found.join("\n") + "\n",
        problems: vec![format!(
            "{} problem(s) in {count} requirement(s)",
            found.len()
        )],
    }
}

fn list(project: &Project, args: &ListArgs) -> Result<Output, String> {
    if let Some(domain) = &args.domain {
        ensure_known("domain", domain, &project.config.domains)?;
    }
    if let Some(tag) = &args.tag {
        ensure_known("tag", tag, &project.config.tags)?;
    }
    let (shown, left_out): (Vec<_>, Vec<_>) = project
        .requirements
        .iter()
        .filter(|r| args.domain.as_ref().is_none_or(|d| r.id.is_in_domain(d)))
        .filter(|r| args.tag.as_ref().is_none_or(|t| r.header.tags.contains(t)))
        .partition(|r| match args.state {
            Some(state) => r.header.state == state,
            None => !r.header.state.no_longer_holds(),
        });
    if args.state.is_none() && !left_out.is_empty() {
        report(&format!(
            "note: left out {} rule(s) that no longer hold, list them with --state replaced, retired or discarded",
            left_out.len()
        ));
    }
    let text = if args.full {
        render_all(project, &shown)
    } else {
        shown
            .iter()
            .map(|r| format!("{}  {:<8}  {}\n", r.id, r.header.state, r.header.title))
            .collect()
    };
    Ok(Output {
        text,
        problems: Vec::new(),
    })
}

fn ensure_known(what: &str, name: &str, known: &BTreeMap<String, String>) -> Result<(), String> {
    if known.contains_key(name) {
        return Ok(());
    }
    let names: Vec<&str> = known.keys().map(String::as_str).collect();
    Err(format!(
        "unknown {what} `{name}`, config.yaml has: {}",
        names.join(", ")
    ))
}

fn show(project: &Project, ids: &[Id]) -> Output {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    for id in ids {
        let before = found.len();
        found.extend(project.requirements.iter().filter(|r| r.id == *id));
        if found.len() == before {
            problems.push(format!("{id} not found"));
        }
    }
    Output {
        text: render_all(project, &found),
        problems,
    }
}

fn related(project: &Project, rule: &str, search_words: &str) -> Result<Output, String> {
    let existing = if let Ok(id) = rule.parse::<Id>() {
        let found = project.requirements.iter().find(|r| r.id == id);
        Some(found.ok_or(format!("{id} not found"))?)
    } else {
        let path = Path::new(rule)
            .canonicalize()
            .map_err(|e| format!("`{rule}` is neither an ID nor a file that can be read: {e}"))?;
        project
            .requirements
            .iter()
            .find(|r| Path::new(&r.path).canonicalize().is_ok_and(|p| p == path))
    };

    let mut problems = Vec::new();
    let related = if let Some(r) = existing {
        related::find(
            project,
            Some(&r.id),
            &r.header,
            &r.text,
            search_words,
            &[],
            related::FULL,
        )
    } else {
        let (header, text) = read_draft(Path::new(rule)).map_err(|e| format!("{rule}: {e}"))?;
        for id in header.links() {
            if !project.requirements.iter().any(|r| r.id == *id) {
                problems.push(format!("{rule}: {id} not found"));
            }
        }
        related::find(
            project,
            None,
            &header,
            &text,
            search_words,
            &[],
            related::FULL,
        )
    };
    Ok(Output {
        text: render_related(project, &related),
        problems,
    })
}

const NEXT_STEP: &str = "\
If one of them and the new rule cannot both hold in some case, write nothing yet and ask the user which of the two holds. If the
user has decided to change a rule, only that rule is settled: a contradiction with any other is still a question to ask first,
not a remark to add afterwards. Otherwise write the rule with this one command:
reqmd add --prefix <KIND-DOMAIN> --title \"<what holds, in one short sentence>\" --text \"<the rule>\" --search-words \"<the same words>\" --judged \"<ID>: <a case and why both hold in it>\"
Repeat `--judged` for the first 3 rules, not counting replaced ones. Further options, only if needed, there are no others:
--replaces <ID>      it takes the place of this rule, which holds until the new one is built; `reqmd show <ID>` prints it in full
--exception-to <ID>  the user wants an exception to this rule
--scenario \"<title>
Given <...>
When <...>
Then <...>\"          an example, more steps start with And
--state active       it is built already, otherwise it is `planned`
";

/// Short, as an agent reads it before every new rule.
fn related_to_text(project: &Project, text: &str, search_words: &str) -> Output {
    let no_fields = Header::default();
    let closest = |words, most| related::find(project, None, &no_fields, text, words, &[], most);
    let related = closest(search_words, related::SHORT);
    let mut rules = related.matches;
    rules.extend(related.neighbours);
    if let Some(domain) = rules.first().map(|best| best.id.domain()) {
        // A rule that stands against a change often shares its domain, but few words. Rare search words would push it
        // back again.
        let more = closest("", usize::MAX).matches.into_iter();
        let same_domain = more.filter(|r| r.id.is_in_domain(&domain));
        let missing: Vec<&Requirement> = same_domain
            .filter(|r| !rules.iter().any(|shown| shown.id == r.id))
            .take(related::SAME_DOMAIN)
            .collect();
        rules.extend(missing);
    }
    let mut lines: String = rules.iter().map(|rule| render_short(rule)).collect();
    if lines.is_empty() {
        lines += "no related rules\n";
    }
    let entries = |list: &BTreeMap<String, String>| {
        let entries: Vec<String> = list.iter().map(|(k, s)| format!("{k} ({s})")).collect();
        entries.join(", ")
    };
    Output {
        text: format!(
            "{lines}\n{NEXT_STEP}Kinds: {}\nDomains: {}\n",
            entries(&project.config.kinds),
            entries(&project.config.domains)
        ),
        problems: Vec::new(),
    }
}

fn render_short(requirement: &Requirement) -> String {
    let Requirement { id, header, .. } = requirement;
    format!("{id} ({}) {}\n", header.state, requirement.rule())
}

fn render_related(project: &Project, related: &Related) -> String {
    format!(
        "=== Best matches, best first: {} ===\n\n{}\n=== Direct neighbours not listed above: {} ===\n\n{}",
        related.matches.len(),
        render_all(project, &related.matches),
        related.neighbours.len(),
        render_all(project, &related.neighbours),
    )
}

fn render_all(project: &Project, requirements: &[&Requirement]) -> String {
    let texts: Vec<String> = requirements.iter().map(|r| render(project, r)).collect();
    texts.join("---\n")
}

fn render(project: &Project, requirement: &Requirement) -> String {
    let Requirement {
        id, header, text, ..
    } = requirement;
    let mut lines = vec![
        format!("{id}  {}", header.title),
        format!("state: {}", header.state),
    ];
    if let Some(rationale) = &header.rationale {
        lines.push(format!("rationale: {rationale}"));
    }
    if let Some(reason) = &header.reason {
        lines.push(format!("reason: {reason}"));
    }
    if !header.tags.is_empty() {
        lines.push(format!("tags: {}", header.tags.join(", ")));
    }

    for (label, target) in links(project, requirement) {
        let found = project.requirements.iter().find(|r| r.id == *target);
        let target = found.map_or(format!("{target}  (not found)"), summary);
        lines.push(format!("{label}: {target}"));
    }
    format!("{}\n\n{text}\n", lines.join("\n"))
}

/// The relations of a rule from both sides, each with its name.
fn links<'a>(project: &'a Project, requirement: &'a Requirement) -> Vec<(&'static str, &'a Id)> {
    type Links = fn(&Requirement) -> &Vec<Id>;
    let kinds: [(&str, &str, Links); 3] = [
        ("exception to", "exception", |r| {
            &r.header.relations.exception_to
        }),
        ("uses", "used by", |r| &r.header.relations.uses),
        ("replaces", "replaced by", |r| &r.header.replaces),
    ];
    let mut found = Vec::new();
    for (label, reverse_label, links) in kinds {
        found.extend(links(requirement).iter().map(|id| (label, id)));
        let others = project.requirements.iter();
        let naming = others.filter(|other| links(other).contains(&requirement.id));
        found.extend(naming.map(|other| (reverse_label, &other.id)));
    }
    found
}

fn summary(requirement: &Requirement) -> String {
    let Requirement { id, header, .. } = requirement;
    match header.state {
        State::Active => format!("{id}  {}", header.title),
        state => format!("{id}  {} ({state})", header.title),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn command_line_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn the_agent_instructions_mention_every_command() {
        let instructions = include_str!("agent-instructions.md");
        for command in Cli::command().get_subcommands() {
            let name = command.get_name();
            assert!(
                name == "agent-instructions" || instructions.contains(&format!("reqmd {name}")),
                "{name}"
            );
        }
    }
}
