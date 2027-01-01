---
id: TASK-21
title: >-
  Measure whether agents notice more contradictions with `reqmd`, repeatable for
  everybody
status: In Progress
assignee:
  - '@claude'
created_date: '2027-01-01T22:58:00Z'
updated_date: '2027-01-01T23:38:10Z'
field_updated_at:
  content: '2027-01-01T23:38:10.490Z'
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
- [ ] #1 A script runs, rates and counts the measurement, and a run that is finished is not repeated
- [ ] #2 The agents cannot see the expected rules, and the rating does not know the group
- [ ] #3 Answers, ratings and results are checked in, without personal data
- [ ] #4 `README.md` shows the new numbers with their limits
- [ ] #5 `make` has a target that says that it costs money, and the CI does not run it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The first trial with 0.12.3 showed no difference for new rules, and a higher price with `reqmd`. That led to TASK-22 to TASK-24. The user then asked for a larger measurement of replacements, as they showed the first difference. 12 changes with a hidden contradiction and 8 without were written down and committed before the run. The two changes known from the trial are left out.

Results with 0.15.0 are recorded: 80 runs for changed rules and 40 for rules that contradict nothing. The 40 drafts that contradict a rule were not run again. `README.md` still has the old numbers.
<!-- SECTION:NOTES:END -->
