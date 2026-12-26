---
id: TASK-7
title: Change the state of a requirement
status: To Do
assignee: []
created_date: '2026-12-26T19:25:17Z'
updated_date: '2026-12-26T20:58:21Z'
field_updated_at:
  content: '2026-12-26T20:58:21.813Z'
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
State changes keep the ID and the reason, so nobody has to edit the frontmatter by hand and forget a required field.

| Event | Command | New state |
| --- | --- | --- |
| a planned rule is built | `reqmd activate <id>` | `active` |
| a rule no longer holds | `reqmd retire <id> --reason "..."` | `retired` |
| a planned rule will not be built | `reqmd discard <id> --reason "..."` | `discarded` |

An old rule becomes `replaced` through its successors, there is no command of its own for that. As agents run the commands, a missing reason is an error that names the option, not a question at the prompt.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `activate` and `discard` accept only a `planned` rule, `retire` only an `active` one; anything else is refused and changes nothing
- [ ] #2 `retire` and `discard` refuse without a reason
- [ ] #3 As soon as all successors of a rule that are not `discarded` are `active`, and there is at least one, the same command sets the old rule to `replaced`; it refuses without a reason for that
- [ ] #4 Each command names every rule that still refers to a rule that no longer holds because of it
<!-- AC:END -->
