---
id: TASK-3
title: Read requirements and show them by ID, domain and state
status: Done
assignee: []
created_date: '2026-12-26T19:25:10Z'
updated_date: '2026-12-26T21:08:49Z'
field_updated_at:
  status: '2026-12-26T21:08:49.413Z'
  content: '2026-12-26T21:08:49.413Z'
labels: []
milestone: m-0
dependencies:
  - TASK-1
  - TASK-2
modified_files:
  - src/requirement.rs
  - src/project.rs
  - src/main.rs
  - tests/cli.rs
  - Cargo.toml
  - Cargo.lock
priority: high
type: feature
ordinal: 3000
workflow_history:
  - at: '2026-12-26T19:25:11Z'
    status: To Do
  - at: '2026-12-26T21:06:25Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T21:08:49Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An agent has to read a rule, or a whole domain in one go: with one file per requirement, opening hundreds of files one by one would cost more than one long document. The format of the files: `docs/file-format.md`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `reqmd show <id>` prints a requirement and its relations from both sides
- [x] #2 A file that cannot be read is reported with its path and the reason, and the others are still shown
- [x] #3 `reqmd list --full --domain <domain>` prints a whole domain as one text
- [x] #4 `reqmd list` filters by domain, state and tag
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. src/requirement.rs: parse IDs, the frontmatter and the text of one file
2. src/project.rs: find .requirements from any subfolder, load config.yaml and all files, collect unreadable files
3. src/main.rs: the commands list and show; show takes several IDs, so an agent needs one call
4. tests/cli.rs runs the binary on a made-up library

list shows only planned and active rules unless --state is given, and says on stderr how many others it left out. Output is plain text and never shortened, so an agent reads few tokens but never takes a part for the whole.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
reqmd list and reqmd show read the format of docs/file-format.md. Verified by 19 tests, by hand on a made-up library and by a green CI run; the installed version prints 3000 rules in full in 0.3 seconds. Fixed on the way: reqmd crashed when a reader such as head closed the output early. YAML is read with serde-saphyr, as serde_yaml is deprecated and its forks had no release since 2024. Follow-up for TASK-4: reading reports only the first problem of a file, and scenarios, reason and dangling links are not checked yet.
<!-- SECTION:FINAL_SUMMARY:END -->
