---
id: TASK-4
title: '`check` finds what is wrong with the requirements'
status: To Do
assignee: []
created_date: '2026-12-26T19:25:11Z'
updated_date: '2026-12-26T19:45:47Z'
field_updated_at:
  content: '2026-12-26T19:45:47.770Z'
labels: []
milestone: m-0
dependencies:
  - TASK-3
priority: high
type: feature
ordinal: 4000
workflow_history:
  - at: '2026-12-26T19:25:13Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Runs in the CI of a project and fails when the files contradict the format or each other formally. It cannot judge meaning.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Reports duplicate IDs, unknown fields, states, goals and areas, and relations to IDs that do not exist or are no longer in force
- [ ] #2 Exits with an error if anything is reported, and names file and reason for each
<!-- AC:END -->
