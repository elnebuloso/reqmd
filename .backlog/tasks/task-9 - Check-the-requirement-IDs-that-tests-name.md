---
id: TASK-9
title: Check the requirement IDs that tests name
status: To Do
assignee: []
created_date: '2026-12-26T19:25:20Z'
updated_date: '2026-12-26T19:49:46Z'
field_updated_at:
  content: '2026-12-26T19:49:46.908Z'
labels: []
milestone: m-0
dependencies:
  - TASK-4
priority: medium
type: feature
ordinal: 9000
workflow_history:
  - at: '2026-12-26T19:25:22Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Tests name the ID of the rule they check. Reading that from the tests keeps it true; a list kept by hand goes stale.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The project configures which files are tests
- [ ] #2 `check` reports a test that names an unknown ID, one no longer in force, or one still planned
- [ ] #3 `list` can show requirements in force that neither a test names nor a `verification` covers
<!-- AC:END -->
