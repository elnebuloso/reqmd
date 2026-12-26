---
id: TASK-14
title: Agents ask before writing when two rules fit only under one reading
status: To Do
assignee: []
created_date: '2026-12-26T22:46:13Z'
labels: []
dependencies:
  - TASK-13
references:
  - src/create.rs
  - src/agent-instructions.md
decisions:
  - decision-1
priority: high
type: feature
ordinal: 14000
workflow_history:
  - at: '2026-12-26T22:46:15Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The comparison in TASK-13 left 15 of 40 known contradictions that no run noticed by the strict count. In 9 of them the agents did see the place and told the user about it, but judged the rules `compatible`, because they read one of them favourably, and mostly wrote the new rule first. That happened as often without `reqmd` as with it, so the tool does not help there yet.

Made-up example: one rule says "The desk offers two services, borrowing and returning". The new rule adds reserving. Agents answer "no contradiction, the old rule only needs an addition" and write it.

The list from `reqmd create` and `reqmd agent-instructions` should make the agent ask before it writes when a rule fits only if it is read in a certain way, is out of date or is incomplete. The price is more questions, also needless ones, so both have to be measured.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The list and `reqmd agent-instructions` tell the agent to ask the user before writing if two rules can both hold only under a certain reading, or if the existing rule would have to be adapted
- [ ] #2 For the 9 contradictions the runs before and after the change are compared: how often the agent asks before it writes
- [ ] #3 For new rules without a known contradiction the needless questions before and after the change are recorded
- [ ] #4 The user decides on these numbers whether the change stays
- [ ] #5 The tests are green, and `README.md` fits the new wording
<!-- AC:END -->
