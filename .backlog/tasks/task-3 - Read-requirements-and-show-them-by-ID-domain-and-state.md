---
id: TASK-3
title: Read requirements and show them by ID, domain and state
status: To Do
assignee: []
created_date: '2026-12-26T19:25:10Z'
updated_date: '2026-12-26T20:49:04Z'
field_updated_at:
  content: '2026-12-26T20:49:04.200Z'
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
An agent has to read a rule, or a whole domain in one go: with one file per requirement, opening hundreds of files one by one would cost more than one long document. The format of the files: `docs/file-format.md`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `reqmd show <id>` prints a requirement and its relations from both sides
- [ ] #2 A file that cannot be read is reported with its path and the reason, and the others are still shown
- [ ] #3 `reqmd list --full --domain <domain>` prints a whole domain as one text
- [ ] #4 `reqmd list` filters by domain, state and tag
<!-- AC:END -->
