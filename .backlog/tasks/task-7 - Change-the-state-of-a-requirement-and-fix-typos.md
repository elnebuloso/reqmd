---
id: TASK-7
title: Change the state of a requirement and fix typos
status: To Do
assignee: []
created_date: '2026-12-26T19:25:17Z'
labels: []
milestone: m-0
dependencies:
  - TASK-6
priority: high
type: feature
ordinal: 7000
workflow_history:
  - at: '2026-12-26T19:25:18Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
State changes keep the ID and the reason. A typo is no change of meaning, so judging 20 matches for one letter would only keep people from fixing it. Decided: a command of its own renews the hash without a review. It is forbidden for a change of meaning; the tool cannot prevent that, but the diff shows the changed text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A planned requirement can be marked as built or discarded, one in force can be retired with a reason
- [ ] #2 Retiring names every requirement that still refers to it
- [ ] #3 The typo command renews only the hash and says that it is not for changes of meaning
<!-- AC:END -->
