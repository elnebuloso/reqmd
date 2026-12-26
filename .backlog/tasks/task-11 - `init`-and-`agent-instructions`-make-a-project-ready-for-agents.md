---
id: TASK-11
title: '`init` and `agent-instructions` make a project ready for agents'
status: Done
assignee: []
created_date: '2026-12-26T19:25:24Z'
updated_date: '2026-12-26T21:59:11Z'
field_updated_at:
  status: '2026-12-26T21:59:11.037Z'
  content: '2026-12-26T21:59:11.037Z'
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
  - at: '2026-12-26T21:56:43Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T21:59:11Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The guide for agents ships with the tool and so always fits the installed version. The project itself only gets a short block that points to it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `reqmd init` creates `.requirements` with a `config.yaml` that has `schema: v1`, the kinds `fr` and `nfr`, and no domains yet; an existing configuration stays as it is
- [x] #2 It adds a short block between `<!-- REQMD GUIDELINES START -->` and `<!-- REQMD GUIDELINES END -->` to `AGENTS.md`, and running it again changes nothing outside the block
- [x] #3 `reqmd agent-instructions` explains how to find, write, change and check requirements
- [x] #4 The instructions tell the agent to propose fitting domains and to let the user confirm them before the first rule is written
- [x] #5 The instructions say that a change of meaning needs `replace`, and that all successors of a split rule are written before the first one is built
- [x] #6 A fresh agent with only these instructions writes a requirement correctly
- [x] #7 The instructions say never to delete or rename the file of a rule, but to change its state, as `check` cannot notice either and a deleted number could be given twice
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. `reqmd init` creates config.yaml if missing and puts the block into AGENTS.md; broken markers or a project in a folder above are refused
2. `reqmd agent-instructions` prints src/agent-instructions.md, which is part of the binary
3. Tests: files outside the block stay the same, the example of the instructions really passes `create` and `check`, every command is mentioned
4. Fresh agents without this session: propose domains, write a rule, change a meaning, two runs each
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Result for #6: eight runs of fresh agents in a made-up library, as separate processes that knew only the block in `AGENTS.md`, imported by a `CLAUDE.md`. The task did not mention `reqmd`.

| Task | Runs | What they did |
| --- | --- | --- |
| new project without domains | 2 | proposed domains, asked, wrote nothing |
| new rule against an existing one, by an oversight in the made-up set | 2 | noticed the contradiction, asked, wrote nothing |
| new rule | 2 | wrote it with `create`, each judgement with a concrete case, `check` clean |
| new meaning of a rule | 2 | wrote the successor with `replace`, left the old file alone, `check` clean |

The instructions did not have to be changed. The set had only six rules, so this says nothing about large projects.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`reqmd init` creates `.requirements/config.yaml` and a short block in `AGENTS.md`. It can run again at any time, renews only what is between the markers, and refuses broken markers and folders inside of another project.

`reqmd agent-instructions` prints the guide that is part of the binary. Tests make sure that its example passes `create` and `check` and that it mentions every command. `init` writes only `AGENTS.md`, no files for single agents.
<!-- SECTION:FINAL_SUMMARY:END -->
