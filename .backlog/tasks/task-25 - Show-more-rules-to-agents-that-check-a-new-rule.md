---
id: TASK-25
title: Show more rules to agents that check a new rule
status: Done
assignee:
  - '@claude'
created_date: '2027-01-01T23:35:48Z'
updated_date: '2027-01-01T23:38:10Z'
field_updated_at:
  status: '2027-01-01T23:38:10.320Z'
  content: '2027-01-01T23:38:10.320Z'
labels: []
dependencies: []
references:
  - tests/agents/results.md
priority: high
type: feature
ordinal: 25000
workflow_history:
  - at: '2027-01-01T23:35:50Z'
    status: In Progress
  - at: '2027-01-01T23:38:10Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the measurement with 0.15.0 agents with `reqmd` told the user about 21 of 24 hidden contradictions, without it 23 of 24. In all three misses the contradicting rule was not in the list that `related --text` printed first, and the block in `AGENTS.md` says that no other search is needed.

Tried on the 24 queries of these runs and on all drafts: leaving out numbers, other weights, titles counted twice, the sentences of the domains. None of it helped without doing harm elsewhere. The missed rules were on the places 21 to 30. With 30 lines all 24 are found.

A line costs about 30 tokens, so ten more hardly change the price. `create` and `replace` stay at 20, as every rule in their list has to be judged.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `related --text` prints up to 30 rules, a draft in a file still gets 20
- [x] #2 The queries of the agents are part of `make search`, and the result names how many of their rules are found
- [x] #3 The changes with a hidden contradiction are measured again with agents
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`related --text` prints up to 30 rules instead of 20. A draft in a file still gets 20, as every rule in its list has to be judged.

- The 24 queries that agents used with 0.15.0 are in `tests/search/queries.yaml`. 21 of the contradicting rules are in the first 20, all 24 in the first 30.
- The 12 changes with a hidden contradiction were run again, twice each, only with `reqmd`:

| | 0.15.0 | now | without `reqmd` |
| --- | --- | --- | --- |
| told the user about the contradiction | 21 of 24 | 23 of 24 | 23 of 24 |
| and asked before writing | 17 of 24 | 21 of 24 | 17 of 24 |
| rules wrongly called a contradiction | 0 | 1 | 0 |

- The one miss names two other rules about the waiting list instead of the expected one and asks as well.
- The mean price of these runs is 0.084 USD.

Limit: the list was made longer because of these very cases, so they cannot show that it is long enough for others. This run was made with a build before the release and is not in `tests/agents/runs.json`.
<!-- SECTION:FINAL_SUMMARY:END -->
