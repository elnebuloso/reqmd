---
id: TASK-8
title: '`impact` shows what to look through after a change'
status: To Do
assignee: []
created_date: '2026-12-26T19:25:19Z'
labels: []
milestone: m-0
dependencies:
  - TASK-3
priority: medium
type: feature
ordinal: 8000
workflow_history:
  - at: '2026-12-26T19:25:20Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a rule changes, others may no longer fit. In a real set, the most referenced rule had 16 direct neighbours but 184 over all steps, so only direct neighbours are useful.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `reqmd impact <id>` lists direct neighbours: for `uses` and `exception_to` those that point to the rule, for `delimits` both sides
- [ ] #2 It lists the test files that name the ID
<!-- AC:END -->
