---
id: TASK-4
title: '`check` finds what is wrong with the requirements'
status: Done
assignee: []
created_date: '2026-12-26T19:25:11Z'
updated_date: '2026-12-26T21:14:41Z'
field_updated_at:
  status: '2026-12-26T21:14:41.703Z'
  content: '2026-12-26T21:14:41.703Z'
labels: []
milestone: m-0
dependencies:
  - TASK-3
modified_files:
  - src/check.rs
  - src/requirement.rs
  - src/project.rs
  - src/main.rs
  - tests/check.rs
  - tests/cli.rs
  - tests/common/mod.rs
  - docs/file-format.md
  - Cargo.toml
  - Cargo.lock
priority: high
type: feature
ordinal: 4000
workflow_history:
  - at: '2026-12-26T19:25:13Z'
    status: To Do
  - at: '2026-12-26T21:10:53Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T21:14:41Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Runs in the CI of a project and fails when the files contradict the format or each other formally. It cannot judge meaning.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Exits with an error if anything is reported, and names file and reason for each
- [x] #2 Reports every violation of `docs/file-format.md`, with one test for each rule stated there
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Clarify docs/file-format.md: no comments in the fields, no links to itself, old rules may keep links to other old rules
2. Read config.yaml strictly, refuse comments in the frontmatter, report requirement files outside the folder of a kind
3. src/check.rs: one function each for configuration, file, fields, links, replacing and text; all problems at once, with path and line
4. tests/check.rs: a table with one broken file per rule, one library without problems, and the example of the format page
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
reqmd check reports every violation of docs/file-format.md at once, with path and, for the text, the line; it exits with 1 if there is any. Verified by 30 tests in total, with one broken file per rule and the example of the format page as a valid case, by hand and by a green CI run; 3000 rules take 0.4 seconds with the installed version. The format page now also says: no comments in the fields, as YAML cuts text off at ` #`; no links of a rule to itself; rules that no longer hold keep their links. list and show refuse such comments too. Known limit: headings underlined with === or --- are not noticed. If the fields of a file cannot be read, only that one problem is reported for it.
<!-- SECTION:FINAL_SUMMARY:END -->
