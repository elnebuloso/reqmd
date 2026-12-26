---
id: TASK-11
title: '`init` and `agent-instructions` make a project ready for agents'
status: To Do
assignee: []
created_date: '2026-12-26T19:25:24Z'
updated_date: '2026-12-26T21:16:26Z'
field_updated_at:
  content: '2026-12-26T21:16:26.725Z'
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
- [ ] #1 `reqmd init` creates `.requirements` with a `config.yaml` that has `schema: v1`, the kinds `fr` and `nfr`, and no domains yet; an existing configuration stays as it is
- [ ] #2 It adds a short block between `<!-- REQMD GUIDELINES START -->` and `<!-- REQMD GUIDELINES END -->` to `AGENTS.md`, and running it again changes nothing outside the block
- [ ] #3 `reqmd agent-instructions` explains how to find, write, change and check requirements
- [ ] #4 The instructions tell the agent to propose fitting domains and to let the user confirm them before the first rule is written
- [ ] #5 The instructions say that a change of meaning needs `replace`, and that all successors of a split rule are written before the first one is built
- [ ] #6 A fresh agent with only these instructions writes a requirement correctly
- [ ] #7 The instructions say never to delete or rename the file of a rule, but to change its state, as `check` cannot notice either and a deleted number could be given twice
<!-- AC:END -->
