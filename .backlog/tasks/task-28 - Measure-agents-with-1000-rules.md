---
id: TASK-28
title: Measure agents with 1000 rules
status: In Progress
assignee:
  - '@claude'
created_date: '2027-01-02T00:16:17Z'
labels: []
dependencies: []
references:
  - tests/agents/README.md
priority: high
type: feature
ordinal: 28000
workflow_history:
  - at: '2027-01-02T00:16:19Z'
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With 230 rules agents with `reqmd` need about half the money and report as many hidden contradictions as without it. Whether `reqmd` gains when there are many hundred rules was not measured yet.

Settled with the user: 28 changes with a hidden contradiction and 8 without, with and without `reqmd`, twice each, 144 runs with all 1000 rules. At most 30 USD. What counts as right is the same as for 230 rules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 144 runs with 1000 rules are recorded and rated
- [ ] #2 `results.md` shows both sizes
- [ ] #3 `README.md` says what changes with the size, also if it is not in favour of `reqmd`
<!-- AC:END -->
