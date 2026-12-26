---
id: TASK-7
title: Change the state of a requirement
status: Done
assignee: []
created_date: '2026-12-26T19:25:17Z'
updated_date: '2026-12-26T21:53:05Z'
field_updated_at:
  status: '2026-12-26T21:53:05.819Z'
  content: '2026-12-26T21:53:05.819Z'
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
  - at: '2026-12-26T21:52:32Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T21:53:05Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4]}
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
- [x] #1 `activate` and `discard` accept only a `planned` rule, `retire` only an `active` one; anything else is refused and changes nothing
- [x] #2 `retire` and `discard` refuse without a reason
- [x] #3 As soon as all successors of a rule that are not `discarded` are `active`, and there is at least one, the same command sets the old rule to `replaced`; it refuses without a reason for that
- [x] #4 Each command names every rule that still refers to a rule that no longer holds because of it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. src/change.rs takes over from create what both need: old rules that are due, new file contents, rules that still refer, writing
2. `activate <id> [--reason]`, `retire <id> --reason`, `discard <id> --reason [--replaced-reason]`; the last option is for an old rule that becomes `replaced` because its last missing successor is discarded
3. Refuse whatever would leave the changed rule in a state that `check` reports, before anything is written
4. Tests for each command, each refusal and split rules
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`reqmd activate`, `retire` and `discard` change the state of a rule and keep the rest of its file. If that completes the successors of an old rule, the same command sets it to `replaced`; `discard` takes the reason for that from `--replaced-reason`, as `--reason` is for the discarded rule.

Refused, with nothing written: a wrong state, a missing reason, a rule that `check` would report afterwards, files that cannot be read and an ID used twice. `retire` still works if other rules refer to the rule: it names them, and `check` reports them until they are adapted.
<!-- SECTION:FINAL_SUMMARY:END -->
