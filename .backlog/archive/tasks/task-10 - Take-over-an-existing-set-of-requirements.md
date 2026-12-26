---
id: TASK-10
title: Take over an existing set of requirements
status: To Do
assignee: []
created_date: '2026-12-26T19:25:22Z'
labels: []
milestone: m-0
dependencies:
  - TASK-4
priority: high
type: feature
ordinal: 10000
workflow_history:
  - at: '2026-12-26T19:25:24Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A project that already has requirements writes them in the format of `reqmd` itself. Judging several hundred existing rules one by one before the first use would keep everyone away, so they are accepted once as they are.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One command accepts all valid files that were never reviewed and says how many
- [ ] #2 It changes nothing if `check` reports any other problem
- [ ] #3 It does not renew a review that a later change made stale
<!-- AC:END -->
