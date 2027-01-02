---
id: TASK-29
title: Show agents more rules of the domain that is most affected
status: In Progress
assignee:
  - '@claude'
created_date: '2027-01-02T00:30:12Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With 1000 rules agents with `reqmd` missed 6 of 56 hidden contradictions, all in three changes. In two of them the contradicting rule was not in the list. It often belongs to the same domain as the best match, but shares few words with the query.

Settled with the user: after the 30 closest rules the list also has the 20 closest ones from the domain of the best match, ranked by the rule alone without the search words. Then the 72 runs with `reqmd` are repeated.

Limit: the idea comes from looking at these very cases.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `related --text` adds up to 20 rules of the domain of the best match
- [ ] #2 `make search` reports the whole list, and nothing that was found before is lost
- [ ] #3 The runs with `reqmd` and 1000 rules are repeated
<!-- AC:END -->
