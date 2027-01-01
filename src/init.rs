use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::Output;
use crate::create::write_new;
use crate::project::find_root;

const CONFIG: &str = "\
schema: v1
kinds:
  fr: What the system does
  nfr: How well the system does it
domains: {}
";

const START: &str = "<!-- REQMD GUIDELINES START -->";
const END: &str = "<!-- REQMD GUIDELINES END -->";
const GUIDELINES: &str = "
## Requirements

The requirements of this project are in `.requirements` and managed with `reqmd`. Before you write or change one, or change
behaviour that one could describe, run this as your first step:

```sh
reqmd related --text \"<the new rule>\" --search-words \"<5 to 10 other words for the same things, and the opposite action>\"
```

It prints the closest rules in force, no other search is needed. If one contradicts the new rule, write nothing and ask the
user which of the two holds. Otherwise run `reqmd agent-instructions` and follow it to write the rule.
";

/// Sets up the project in `folder` and leaves alone what is there already.
pub fn init(folder: &Path) -> Result<Output, String> {
    let root = folder.join(".requirements");
    if let Some(found) = find_root(folder).filter(|found| *found != root) {
        return Err(format!(
            "this folder belongs to the project with {}",
            found.display()
        ));
    }
    let agents = folder.join("AGENTS.md");
    let before = match fs::read_to_string(&agents) {
        Ok(content) => content,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("AGENTS.md: {e}")),
    };
    let after = with_guidelines(&before).map_err(|e| format!("AGENTS.md: {e}"))?;

    let mut lines = Vec::new();
    let config = root.join("config.yaml");
    if config.exists() {
        lines.push(".requirements/config.yaml exists, left as it is");
    } else {
        fs::create_dir_all(&root).map_err(|e| format!(".requirements: {e}"))?;
        write_new(&config, CONFIG)?;
        lines.push("created .requirements/config.yaml, add domains before the first rule");
    }
    if after == before {
        lines.push("AGENTS.md is up to date");
    } else {
        fs::write(&agents, after).map_err(|e| format!("AGENTS.md: {e}"))?;
        lines.push("AGENTS.md now points to `reqmd agent-instructions`");
    }
    Ok(Output {
        text: lines.join("\n") + "\n",
        problems: Vec::new(),
    })
}

/// Replaces what is between the markers, or adds the block at the end.
fn with_guidelines(content: &str) -> Result<String, String> {
    let line_break = if content.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let guidelines = GUIDELINES.replace('\n', line_break);

    let starts: Vec<_> = content.match_indices(START).collect();
    let ends: Vec<_> = content.match_indices(END).collect();
    match (&starts[..], &ends[..]) {
        ([], []) => {
            let gap = match content {
                "" => "",
                _ if content.ends_with('\n') => line_break,
                _ => &line_break.repeat(2),
            };
            Ok(format!(
                "{content}{gap}{START}{guidelines}{END}{line_break}"
            ))
        }
        ([(start, _)], [(end, _)]) if start < end => Ok(format!(
            "{}{guidelines}{}",
            &content[..start + START.len()],
            &content[*end..]
        )),
        _ => Err(format!(
            "expected `{START}` and `{END}` once each and in this order, correct them first"
        )),
    }
}
