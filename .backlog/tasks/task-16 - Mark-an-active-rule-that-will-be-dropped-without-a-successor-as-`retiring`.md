---
id: TASK-16
title: Mark an active rule that will be dropped without a successor as `retiring`
status: Done
assignee: []
created_date: '2026-12-27T00:37:00Z'
updated_date: '2026-12-27T00:39:36Z'
field_updated_at:
  status: '2026-12-27T00:39:36.881Z'
  content: '2026-12-27T00:39:36.881Z'
labels: []
dependencies: []
references:
  - https://github.com/elnebuloso/reqmd/issues/4
priority: medium
type: feature
ordinal: 16000
workflow_history:
  - at: '2026-12-27T00:37:01Z'
    status: To Do
  - at: '2026-12-27T00:37:52Z'
    from: To Do
    status: In Progress
  - at: '2026-12-27T00:39:36Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A rule can still hold although it is already decided that it goes away without a successor. Today `reqmd retire` ends it at once, `reqmd discard` only takes planned rules, and `check` refuses a `reason` on an active rule. Reproduced with 0.6.0.

Settled with the user:

- A state of its own, `retiring`, with the existing field `reason`. Not an extra field on an `active` rule. A `retiring` rule holds like an `active` one.
- `reqmd retire FR-LOAN-07 --later --reason "..."` sets it, no command of its own.
- `reqmd activate` sets it back to `active` and removes the `reason`.
- `retiring` always means without a successor. If one turns up, the rule goes back to `active` first. Otherwise a discarded successor would leave a rule on `retiring` that nobody decided on again.

Assumed, not confirmed by the user: the final `reqmd retire FR-LOAN-07` keeps the `reason` in the file unless a new `--reason` is given.

Good to know: `with_state` in `src/requirement.rs` expects a rule without a `reason` and would write a second one. `list --state active` no longer shows rules that are `retiring`, `list` without `--state` does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `reqmd retire <ID> --later --reason "..."` sets an `active` rule to `retiring`, and `list`, `list --state retiring` and `show` display it
- [x] #2 A `retiring` rule holds: `related` finds it, and other rules can refer to it in `relations` and in the text
- [x] #3 `reqmd retire <ID>` ends a `retiring` rule, the file then has exactly one `reason`
- [x] #4 `reqmd activate <ID>` sets a `retiring` rule back to `active` and removes the `reason`
- [x] #5 `reqmd replace` refuses a `retiring` rule in `replaces` and names `reqmd activate <ID>` as the way out
- [x] #6 `reqmd retire --later` refuses a rule that a planned rule names in `replaces`
- [x] #7 `reqmd check` reports a `retiring` rule without a `reason` and one that has a successor which is not `discarded`
- [x] #8 `create` and `replace` refuse a draft that is `retiring`
- [x] #9 `docs/file-format.md`, `src/agent-instructions.md` and `README.md` describe the state and `--later`, also that `list --state active` leaves out rules that are `retiring`
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A rule can be `retiring`: it holds, and it is decided that it goes away without a successor. `retire --later` sets it, `retire` ends it, `activate` takes it back.

- The final `retire` keeps the `reason` in the file unless a new one is given, as assumed in the description.
- If two merged branches lead to a `retiring` rule with a planned successor, `check` reports it, and activating one of several successors does not replace the rule too early.
- The state column of `list` is one character wider, so that `retiring` lines up.
- Versions up to 0.6.0 cannot read a file with `state: retiring`.
<!-- SECTION:FINAL_SUMMARY:END -->
