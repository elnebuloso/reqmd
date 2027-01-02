---
id: TASK-28
title: Measure agents with 1000 rules
status: In Progress
assignee:
  - '@claude'
created_date: '2027-01-02T00:16:17Z'
updated_date: '2027-01-02T00:28:37Z'
field_updated_at:
  content: '2027-01-02T00:28:37.803Z'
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
  - at: '2027-01-02T00:28:37Z'
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With 230 rules agents with `reqmd` need about half the money and report as many hidden contradictions as without it. Whether `reqmd` gains when there are many hundred rules was not measured yet.

Settled with the user: 28 changes with a hidden contradiction and 8 without, with and without `reqmd`, twice each, 144 runs with all 1000 rules. At most 30 USD. What counts as right is the same as for 230 rules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 144 runs with 1000 rules are recorded and rated
- [x] #2 `results.md` shows both sizes
- [ ] #3 `README.md` says what changes with the size, also if it is not in favour of `reqmd`
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
With 1000 rules: price 0.10 USD with `reqmd` and 0.23 USD without, hidden contradictions told 50 of 56 and 54 of 56. All 6 misses with `reqmd` come from three changes.

Tried for free on the recorded queries: the 30 rules plus the 20 closest ones from the domain of the best match, ranked by the text without the search words. It shows the contradicting rule for 24 of 24 queries instead of 19, and loses nothing with the 16 control queries and all drafts. Not built yet. The idea came from looking at the misses, so these cases cannot prove that it helps elsewhere.
<!-- SECTION:NOTES:END -->
