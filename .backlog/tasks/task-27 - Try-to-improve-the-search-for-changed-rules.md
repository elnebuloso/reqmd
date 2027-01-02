---
id: TASK-27
title: Try to improve the search for changed rules
status: Done
assignee:
  - '@claude'
created_date: '2027-01-02T00:14:47Z'
updated_date: '2027-01-02T00:14:49Z'
field_updated_at:
  status: '2027-01-02T00:14:49.821Z'
  content: '2027-01-02T00:14:49.821Z'
labels: []
dependencies: []
references:
  - tests/search/results.md
priority: medium
type: spike
ordinal: 27000
workflow_history:
  - at: '2027-01-02T00:14:49Z'
    status: In Progress
  - at: '2027-01-02T00:14:49Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With 1000 rules the list for a changed rule shows the contradicting third rule for 19 of 24 queries. The five misses come from three changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Variants are compared on the 24 queries and on queries that were not used for trying
- [x] #2 The result is recorded, also if nothing is better
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Nothing tried was better, so the search stays as it is.

- For 16 other changes, worded by an agent that did not see the rules, the list of 30 shows a contradicting rule in every case, also with 1000 rules.
- A longer list does not help: with 60 lines still 19 of 24. The missing rules do not share the telling words of the query. Who restores a cancelled booking does not think of the waiting list.
- Tried without gain or with losses elsewhere: numbers left out, other weights, titles counted twice, sentences of the domains, lists for the text and for the words mixed in several ways, rules similar to the best match.
- Two agents named words for what a change affects. One of the two lists found 1 or 2 more of the 24 and lost one of the 16, the other found none more.

The 16 queries are in `tests/search/more/queries.yaml` and part of `make search`.
<!-- SECTION:FINAL_SUMMARY:END -->
