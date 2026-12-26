---
id: TASK-3
title: Read requirements and show them by ID, area and state
status: To Do
assignee: []
created_date: '2026-12-26T19:25:10Z'
updated_date: '2026-12-26T19:41:10Z'
field_updated_at:
  content: '2026-12-26T19:41:10.785Z'
labels: []
milestone: m-0
dependencies:
  - TASK-1
  - TASK-2
priority: high
type: feature
ordinal: 3000
workflow_history:
  - at: '2026-12-26T19:25:11Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An agent has to read a rule, or a whole area in one go: with one file per requirement, opening hundreds of files one by one would cost more than one long document.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `reqmd show <id>` prints a requirement and its relations from both sides
- [ ] #2 `reqmd list --full --area <area>` prints a whole area as one text
- [ ] #3 A file that cannot be read is reported with its path and the reason, and the others are still shown
- [ ] #4 `reqmd list` filters by area, state, goal and tag
<!-- AC:END -->
