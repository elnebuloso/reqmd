---
id: TASK-17
title: Report IDs outside of `.requirements` that do not exist or no longer hold
status: Done
assignee:
  - '@claude'
created_date: '2027-01-01T21:30:52Z'
updated_date: '2027-01-01T21:33:59Z'
field_updated_at:
  status: '2027-01-01T21:33:59.121Z'
  assignee: '2027-01-01T21:33:42.887Z'
  content: '2027-01-01T21:33:59.121Z'
labels: []
dependencies: []
priority: medium
type: feature
ordinal: 17000
workflow_history:
  - at: '2027-01-01T21:30:54Z'
    status: To Do
  - at: '2027-01-01T21:33:42Z'
    from: To Do
    status: In Progress
  - at: '2027-01-01T21:33:59Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Tests, code comments and task files name rules by their ID. When such a rule is `replaced`, `retired` or `discarded`, or an ID does not exist, nobody notices: `reqmd check` only looks at the requirements and at `config.yaml`. An agent that reads the test or the task then follows a rule that no longer holds.

Reproduced with 0.9.0 in a made-up project: `tests/loan_test.py` and `backlog/task-1.md` name `FR-LOAN-01`, which is `replaced` by `FR-LOAN-02`. `reqmd check` reports no problems and exits with 0. The same ID in the text of a rule is reported.

Settled with the user:

- Only a search for IDs in paths listed in `config.yaml`. Nothing is stored in the requirements.
- Active rules without a test are not part of this task and are decided later. The same goes for planned rules without a task.
- Mentions are not rewritten when an ID changes.

Known limit: if two branches took the same number and one rule gets a new one, the old ID still exists and belongs to the other rule. A test that names it is wrong, but this search cannot see it.

Good to know: `Config` in `src/project.rs` refuses unknown fields, so versions up to 0.9.0 cannot read a `config.yaml` with the new entry. `wrong_name` and `without_hyphen` in `src/check.rs` already find the wrong IDs in a text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Paths to search can be listed in `config.yaml`, and a project without them works as before
- [x] #2 An ID in these paths that does not exist is reported with file and line
- [x] #3 An ID in these paths whose rule is `replaced`, `retired` or `discarded` is reported with file, line and state
- [x] #4 Names of a kind that is not in `config.yaml`, such as `AES-GCM-256`, are not reported
- [x] #5 A listed path that does not exist is reported
- [x] #6 `docs/file-format.md`, `src/agent-instructions.md` and `README.md` describe the search and its limit with renumbered rules
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. `references` in `config.yaml` is a plain list of files and folders, relative to the folder that holds `.requirements`. The split into tests and tasks from the proposal is left out, as nothing depends on it yet.
2. `src/references.rs` searches them and reuses `wrong_name` and `without_hyphen`. Hidden files and folders below a listed path, binary files and symbolic links are skipped.
3. Only the command `check` calls it. `Change::problems` also uses `check::run` and must not refuse a change because a test names the old rule.
4. Tests in `tests/references.rs`, then the documentation.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`reqmd check` searches the files and folders listed in `references` of `config.yaml` and reports IDs that do not exist, lack the hyphen before the number or belong to a rule that no longer holds, as errors with file and line.

- `activate`, `retire` and the other commands that change rules do not look at these paths, so a test that names the old rule does not block them. The next `check` reports it.
- Hidden files and folders below a listed path, binary files and symbolic links are skipped.
- IDs are only found as written in the files of the rules, not as `fr_loan_12`.
- Versions up to 0.9.0 refuse a `config.yaml` with `references`.

Verified with `make lint`, `make test` and the made-up project from the description, which now fails with both mentions.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2027-01-01T21:30:54Z by @claude

> Is the search part of `reqmd check` or a command of its own such as `reqmd refs`?

Answered 2027-01-01T21:32:03Z by @claude

> Part of `reqmd check`. Without listed paths nothing changes, and a second command would easily be forgotten. Decided by the user.

### Q2

Asked 2027-01-01T21:30:54Z by @claude

> Is a mention of a rule that no longer holds an error or a warning? Finished tasks may rightly name an old rule.

Answered 2027-01-01T21:32:55Z by @claude

> An error, as inside of the rules. Warnings are easily overlooked. The old rule stays `active` until its successor is, so nothing is reported too early. The documentation says to list only paths that are always kept up to date, so no folder with finished tasks. Decided by the user.
<!-- SECTION:QUESTIONS:END -->
