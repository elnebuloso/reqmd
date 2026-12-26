---
id: TASK-12
title: Write the README and install version 0.1.0
status: Done
assignee: []
created_date: '2026-12-26T19:25:26Z'
updated_date: '2026-12-26T22:03:38Z'
field_updated_at:
  status: '2026-12-26T22:03:38.234Z'
  content: '2026-12-26T22:03:38.234Z'
labels: []
milestone: m-0
dependencies:
  - TASK-11
priority: medium
type: docs
ordinal: 12000
workflow_history:
  - at: '2026-12-26T19:25:25Z'
    status: To Do
  - at: '2026-12-26T22:01:40Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T22:03:38Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Closes the MVP: someone who does not know the tool understands what it is for and can use it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The README says what `reqmd` is for, what it does not do, and shows the first steps
- [x] #2 Version 0.1.0 is tagged and installed on this machine
- [x] #3 All tests are green
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. README.md in English: what for, what it does not do, install, first steps with real output, agents, commands
2. Follow the first steps literally in an empty folder
3. Push, wait for the CI, tag `v0.1.0`, `make install`
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
README.md says what `reqmd` is for, what it does not do and shows the first steps. They were run literally in an empty folder and gave the output shown there.

`v0.1.0` is tagged on the commit with the README and installed from a fresh clone of that tag, with all tests green there and in the CI. No GitHub release and no binaries; how `reqmd` is installed is going to change later.
<!-- SECTION:FINAL_SUMMARY:END -->
