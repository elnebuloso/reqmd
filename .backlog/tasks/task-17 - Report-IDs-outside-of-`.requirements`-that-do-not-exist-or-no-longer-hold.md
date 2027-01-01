---
id: TASK-17
title: Report IDs outside of `.requirements` that do not exist or no longer hold
status: To Do
assignee: []
created_date: '2027-01-01T21:30:52Z'
updated_date: '2027-01-01T21:30:54Z'
field_updated_at:
  content: '2027-01-01T21:30:54.937Z'
labels: []
dependencies: []
priority: medium
type: feature
ordinal: 17000
workflow_history:
  - at: '2027-01-01T21:30:54Z'
    status: To Do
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
- [ ] #1 Paths to search can be listed in `config.yaml`, and a project without them works as before
- [ ] #2 An ID in these paths that does not exist is reported with file and line
- [ ] #3 An ID in these paths whose rule is `replaced`, `retired` or `discarded` is reported with file, line and state
- [ ] #4 Names of a kind that is not in `config.yaml`, such as `AES-GCM-256`, are not reported
- [ ] #5 A listed path that does not exist is reported
- [ ] #6 `docs/file-format.md`, `src/agent-instructions.md` and `README.md` describe the search and its limit with renumbered rules
<!-- AC:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2027-01-01T21:30:54Z by @claude

> Is the search part of `reqmd check` or a command of its own such as `reqmd refs`?

### Q2

Asked 2027-01-01T21:30:54Z by @claude

> Is a mention of a rule that no longer holds an error or a warning? Finished tasks may rightly name an old rule.
<!-- SECTION:QUESTIONS:END -->
