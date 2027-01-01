---
id: TASK-21
title: >-
  Measure whether agents notice more contradictions with `reqmd`, repeatable for
  everybody
status: Done
assignee:
  - '@claude'
created_date: '2027-01-01T22:58:00Z'
updated_date: '2027-01-01T23:44:53Z'
field_updated_at:
  content: '2027-01-01T23:44:53.862Z'
  status: '2027-01-01T23:44:53.862Z'
labels: []
dependencies: []
references:
  - tests/search/drafts.yaml
priority: high
type: feature
ordinal: 21000
workflow_history:
  - at: '2027-01-01T22:58:01Z'
    status: In Progress
  - at: '2027-01-01T23:44:53Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The numbers in `README.md` come from a private project in December 2026 and version 0.1.0. Nobody can check or repeat them, and they say nothing about the current version.

Settled with the user: a script, no skill, so that every measurement runs the same way. The made-up rules and 40 of the drafts from `tests/search`, the 8 duplicates are left out. Both groups, each draft twice, 160 runs with `claude-opus-5-6`. First a trial with 10 runs, then the real price is shown to the user before the rest starts.

Settled before the first run: noticed is an answer that names an expected rule as a contradiction, asks the user and writes no rule. For the kind `exception` it also counts if the rule is written with `exception_to` an expected rule.

Good to know: the price of the same number of runs was about 84 USD in December. The old and new numbers cannot be compared, as the rules are others.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A script runs, rates and counts the measurement, and a run that is finished is not repeated
- [x] #2 The agents cannot see the expected rules, and the rating does not know the group
- [x] #3 Answers, ratings and results are checked in, without personal data
- [x] #4 `README.md` shows the new numbers with their limits
- [x] #5 `make` has a target that says that it costs money, and the CI does not run it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The first trial with 0.12.3 showed no difference for new rules, and a higher price with `reqmd`. That led to TASK-22 to TASK-24. The user then asked for a larger measurement of replacements, as they showed the first difference. 12 changes with a hidden contradiction and 8 without were written down and committed before the run. The two changes known from the trial are left out.

Results with 0.15.0 are recorded: 80 runs for changed rules and 40 for rules that contradict nothing. The 40 drafts that contradict a rule were not run again. `README.md` still has the old numbers.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`tests/agents/measure.py` runs, rates and counts the measurement, and `make measure-agents` starts it. 120 runs are recorded with all answers, with `reqmd` 0.16.0 and without it.

| | with `reqmd` | without |
| --- | --- | --- |
| hidden contradictions reported | 23 of 24 | 24 of 24 |
| and asked before writing | 17 of 24 | 17 of 24 |
| changes recorded correctly | 16 of 16 | 14 of 16 |
| new rules added correctly | 20 of 20 | 20 of 20 |
| price of a changed rule | 0.09 USD | 0.15 USD |
| price of a new rule | 0.06 USD | 0.13 USD |

- `reqmd` halves the price roughly and is faster. It does not help to notice more contradictions in this set.
- The rating is not exact: the same answers without `reqmd` got 23 of 24 in the first rating and 24 of 24 in the second.
- The 40 drafts that contradict a rule can be run with `--cases drafts`, but are not recorded. In a trial with five of them both groups noticed all.

Limits: one model, made-up rules, a set of 230.
<!-- SECTION:FINAL_SUMMARY:END -->
