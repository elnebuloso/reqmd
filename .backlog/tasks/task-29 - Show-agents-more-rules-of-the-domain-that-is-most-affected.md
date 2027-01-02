---
id: TASK-29
title: Show agents more rules of the domain that is most affected
status: Done
assignee:
  - '@claude'
created_date: '2027-01-02T00:30:12Z'
updated_date: '2027-01-02T00:37:22Z'
field_updated_at:
  status: '2027-01-02T00:37:22.818Z'
  content: '2027-01-02T00:37:22.818Z'
labels: []
dependencies: []
references:
  - tests/agents/results.md
priority: high
type: feature
ordinal: 29000
workflow_history:
  - at: '2027-01-02T00:30:14Z'
    status: In Progress
  - at: '2027-01-02T00:37:22Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With 1000 rules agents with `reqmd` missed 6 of 56 hidden contradictions, all in three changes. In two of them the contradicting rule was not in the list. It often belongs to the same domain as the best match, but shares few words with the query.

Settled with the user: after the 30 closest rules the list also has the 20 closest ones from the domain of the best match, ranked by the rule alone without the search words. Then the 72 runs with `reqmd` are repeated.

Limit: the idea comes from looking at these very cases.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `related --text` adds up to 20 rules of the domain of the best match
- [x] #2 `make search` reports the whole list, and nothing that was found before is lost
- [x] #3 The runs with `reqmd` and 1000 rules are repeated
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`related --text` shows the 30 closest rules and then up to 20 more from the domain of the best match.

| 36 changes with 1000 rules, twice each | 0.16.0 | now | without `reqmd` |
| --- | --- | --- | --- |
| hidden contradictions told | 50 of 56 | 53 of 56 | 55 of 56 |
| and asked before writing | 35 of 56 | 35 of 56 | 44 of 56 |
| price of a run | 0.10 USD | 0.11 USD | 0.23 USD |

- `make search` shows the contradicting rule for 24 of 24 queries instead of 19, and for 19 of 20 instead of 18 in the queries that were not used for trying.
- In two of the three misses the agent names the rule and asks about it, but calls it no contradiction. Only one is a real miss.
- The same answers without `reqmd` got 54 in the first rating and 55 in the second.
- Agents with `reqmd` write first and mention the contradiction afterwards more often than those without.
<!-- SECTION:FINAL_SUMMARY:END -->
