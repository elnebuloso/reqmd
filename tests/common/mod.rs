// Each test file is compiled on its own and uses only a part of this.
#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const CONFIG: &str = "schema: v1
kinds:
  fr: What the system does
domains:
  loan: Borrowing, extending and returning books
  user: Readers and their accounts
tags:
  fair-access: Every reader gets a fair chance to borrow a book
";

const EXTEND: &str = "---
title: A loan can be extended
state: active
---
A reader can extend a loan before it is due.
";

const RESERVED: &str = "---
title: A reserved book cannot be extended
state: active
tags: [fair-access]
relations:
  exception_to: [FR-LOAN-03]
---
A reader MUST NOT extend a loan while someone else has reserved the book.

## Scenario: Reserved by another reader
- **Given** Ben has borrowed a book that Anna has reserved
- **When** Ben extends his loan
- **Then** it is refused
";

const TWO_WEEKS: &str = "---
title: A loan lasts two weeks
state: replaced
reason: Readers asked for more time
---
A loan lasts two weeks.
";

const FOUR_WEEKS: &str = "---
title: A loan lasts four weeks
state: planned
replaces: [FR-LOAN-05]
---
A loan lasts four weeks.
";

const ACCOUNT: &str = "---
title: A reader has one account
state: active
tags: [fair-access]
relations:
  uses: [FR-LOAN-03]
---
A reader has one account.
";

pub struct Library {
    pub folder: PathBuf,
}

pub struct Run {
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
}

impl Library {
    pub fn new(name: &str) -> Self {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join(".requirements/fr")).unwrap();
        let library = Library { folder };
        library.write("config.yaml", CONFIG);
        library.write("fr/FR-LOAN-03.md", EXTEND);
        library.write("fr/FR-LOAN-05.md", TWO_WEEKS);
        library.write("fr/FR-LOAN-12.md", RESERVED);
        library.write("fr/FR-LOAN-20.md", FOUR_WEEKS);
        library.write("fr/FR-USER-01.md", ACCOUNT);
        library
    }

    pub fn write(&self, path: &str, content: &str) {
        fs::write(self.folder.join(".requirements").join(path), content).unwrap();
    }

    pub fn run(&self, args: &[&str]) -> Run {
        self.run_in("", args)
    }

    pub fn run_in(&self, subfolder: &str, args: &[&str]) -> Run {
        let output = Command::new(env!("CARGO_BIN_EXE_reqmd"))
            .args(args)
            .current_dir(self.folder.join(subfolder))
            .output()
            .unwrap();
        Run {
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
            success: output.status.success(),
        }
    }
}
