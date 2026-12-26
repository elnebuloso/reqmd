---
id: TASK-11
title: '`init` and `agent-instructions` make a project ready for agents'
status: To Do
assignee: []
created_date: '2026-12-26T19:25:24Z'
labels: []
milestone: m-0
dependencies:
  - TASK-6
  - TASK-7
priority: high
type: feature
ordinal: 11000
workflow_history:
  - at: '2026-12-26T19:25:26Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The guide for agents ships with the tool and so always fits the installed version. The project itself only gets a short block that points to it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `reqmd init` creates `.requirements` with its configuration
- [ ] #2 It adds a short block between `<!-- REQMD GUIDELINES START -->` and `<!-- REQMD GUIDELINES END -->` to `AGENTS.md`, and running it again changes nothing outside the block
- [ ] #3 `reqmd agent-instructions` explains how to find, write, change and check requirements
- [ ] #4 A fresh agent with only these instructions writes a requirement correctly
<!-- AC:END -->
