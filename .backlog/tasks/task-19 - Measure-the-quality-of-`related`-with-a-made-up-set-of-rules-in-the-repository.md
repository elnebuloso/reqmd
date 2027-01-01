---
id: TASK-19
title: Measure the quality of `related` with a made-up set of rules in the repository
status: Done
assignee:
  - '@claude'
created_date: '2027-01-01T22:00:03Z'
updated_date: '2027-01-01T22:03:34Z'
field_updated_at:
  status: '2027-01-01T22:03:34.493Z'
  content: '2027-01-01T22:03:34.493Z'
labels: []
dependencies: []
priority: high
type: feature
ordinal: 19000
workflow_history:
  - at: '2027-01-01T22:00:06Z'
    status: In Progress
  - at: '2027-01-01T22:03:34Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The numbers in `README.md` come from the rules of a private project, so nobody can check or repeat them. Nothing notices either if a change makes the search worse, as the tests only cover small cases.

Settled with the user:

- A made-up set of rules, drafts with a known relation to it and the rules expected for each are checked in. The measurement is deterministic, costs nothing and runs in the CI.
- Measuring agents is a second step and not part of this task. It is not deterministic and costs money.
- `README.md` says that the data of the old measurement is not public, and names the false alarms.

Good to know: `related` always prints up to 20 rules. In a set of 34 rules even a random list would contain most of the expected ones, so the set needs about 250. For the same reason a draft that fits no rule cannot be measured here.

The rules expected are written down before the first run. Some drafts are held back: only their totals are reported, so that nobody tunes the search to them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 About 250 made-up rules are checked in, and `reqmd check` finds no problem in them
- [x] #2 Drafts of several kinds name the rules expected, among them the same words, other words, another domain, only another number, duplicate and exception
- [x] #3 `make search` writes at which place the expected rules appear, in total and per kind, to a file in the repository
- [x] #4 `make test` fails if the result differs from that file
- [x] #5 Held back drafts only appear in the totals
- [x] #6 `README.md` says what the old measurement does and does not show, and how to repeat the new one
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`make search` measures at which place `related` shows the rules expected for 48 drafts, in a made-up set of 230 rules in `tests/search`. `make test` fails if the result is not the recorded one.

- First result with the search of 0.11.0: 44 of 55 expected rules are among the 20 matches, 36 among the first 5. Same words and only another number: 16 of 16. Other words: 3 of 10.
- Rules, drafts and expectations were committed before the first measurement. 18 drafts are held back.
- Checked by leaving out the English word stems: the test failed as intended.
- The drafts that fit no rule were left out, as `related` always prints up to 20 rules.
- The set of a test kit made by another agent was the start, 196 rules were added.

Not done: measuring agents, and improving the search for other words.
<!-- SECTION:FINAL_SUMMARY:END -->
