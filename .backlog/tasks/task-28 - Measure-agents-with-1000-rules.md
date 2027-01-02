---
id: TASK-28
title: Measure agents with 1000 rules
status: Done
assignee:
  - '@claude'
created_date: '2027-01-02T00:16:17Z'
updated_date: '2027-01-02T00:54:50Z'
field_updated_at:
  content: '2027-01-02T00:54:50.602Z'
  status: '2027-01-02T00:54:50.602Z'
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
  - at: '2027-01-02T00:54:50Z'
    from: In Progress
    status: Done
    checked: {ac: [3]}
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
- [x] #3 `README.md` says what changes with the size, also if it is not in favour of `reqmd`
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
With 1000 rules: price 0.10 USD with `reqmd` and 0.23 USD without, hidden contradictions told 50 of 56 and 54 of 56. All 6 misses with `reqmd` come from three changes.

Tried for free on the recorded queries: the 30 rules plus the 20 closest ones from the domain of the best match, ranked by the text without the search words. It shows the contradicting rule for 24 of 24 queries instead of 19, and loses nothing with the 16 control queries and all drafts. Not built yet. The idea came from looking at the misses, so these cases cannot prove that it helps elsewhere.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
With `reqmd` 0.17.0 and all 1000 rules, 36 changes, twice each and with both groups:

| | with `reqmd` | without |
| --- | --- | --- |
| hidden contradictions told | 55 of 56 | 55 of 56 |
| and asked before writing | 52 of 56 | 44 of 56 |
| harmless changes recorded correctly | 10 of 10 | 8 of 10 |
| price of a run | 0.09 USD | 0.23 USD |
| time | 12 s | 25 s |

- The price grows from 230 to 1000 rules by half without `reqmd` and hardly with it.
- Asking first is better by 14 points with 1000 rules, 95 % interval 2 to 29, and by 29 points with 230, 8 to 54.
- Agents notice no more contradictions with `reqmd`, in neither size.
- Rules wrongly called a contradiction: 12 in 6 runs with `reqmd`, 6 in 5 runs without, none in harmless changes.

Limits: the list and the hint were improved with some of these cases. Three harmless changes collide with one of the 770 rules and are not counted.
<!-- SECTION:FINAL_SUMMARY:END -->
