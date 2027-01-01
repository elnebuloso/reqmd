---
id: TASK-22
title: Let agents check a new rule with one short command
status: Done
assignee:
  - '@claude'
created_date: '2027-01-01T23:09:16Z'
updated_date: '2027-01-01T23:10:40Z'
field_updated_at:
  status: '2027-01-01T23:10:40.006Z'
  content: '2027-01-01T23:10:40.007Z'
labels: []
dependencies: []
references:
  - tests/agents/README.md
priority: high
type: feature
ordinal: 22000
workflow_history:
  - at: '2027-01-01T23:09:18Z'
    status: In Progress
  - at: '2027-01-01T23:10:40Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a trial with five drafts a run with `reqmd` 0.12.3 cost 0.18 USD and one without 0.11 USD, and both noticed every contradiction. Agents read the whole instructions first, listed or searched the rules themselves and seldom used the search of `reqmd`: about 33000 characters in the profiled run.

A prototype cost 0.05 USD per run and noticed all five as well: the block in `AGENTS.md` names one command that takes the new rule as text and prints one line per related rule. The long instructions are only read to write the rule.

Settled with the user: build the prototype into `reqmd`. The wish was a tenth of the price without `reqmd`. That is out of reach, as an agent that only answers OK costs 0.027 USD already.

Not part of this task: writing a rule that contradicts nothing still needs the instructions and `create`.

Good to know: projects get the new block only by running `reqmd init` again.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `reqmd related --text "..."` takes a new rule without a file and prints one line per related rule, without scenarios
- [x] #2 The block of `reqmd init` names this command and says when to read the instructions
- [x] #3 The search finds as many expected rules with `--text` as with a draft in a file
- [x] #4 The price per run of the finished version is measured again
- [x] #5 `src/agent-instructions.md` and `README.md` are up to date, also that `reqmd init` updates the block
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Agents check a new rule with one command, `reqmd related --text "..." --search-words "..."`, which prints one line per related rule. The block of `reqmd init` names it, and the long instructions are only read to write a rule.

| mean of 5 runs | without `reqmd` | 0.12.3 | now |
| --- | --- | --- | --- |
| price | 0.11 USD | 0.18 USD | 0.05 USD |
| tokens read for the first time | 11927 | 17512 | 5905 |
| tokens read again from the cache | 25457 | 68355 | 14310 |
| tokens written | 987 | 1785 | 704 |

- All five contradictions were noticed in each group.
- With `--text` the search finds 55 of 55 expected rules in the made-up set, with a draft in a file 54.
- The wish was a tenth of the price without `reqmd`. An agent that only answers OK costs 0.027 USD, so not even a quarter can be reached.

Limits: five easy drafts, and only the way to the question to the user. Writing a rule that contradicts nothing was not measured and still needs the instructions and `create`.
<!-- SECTION:FINAL_SUMMARY:END -->
