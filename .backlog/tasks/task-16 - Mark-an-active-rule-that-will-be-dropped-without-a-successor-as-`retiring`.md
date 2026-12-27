---
id: TASK-16
title: Mark an active rule that will be dropped without a successor as `retiring`
status: To Do
assignee: []
created_date: '2026-12-27T00:37:00Z'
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
- [ ] #1 `reqmd retire <ID> --later --reason "..."` sets an `active` rule to `retiring`, and `list`, `list --state retiring` and `show` display it
- [ ] #2 A `retiring` rule holds: `related` finds it, and other rules can refer to it in `relations` and in the text
- [ ] #3 `reqmd retire <ID>` ends a `retiring` rule, the file then has exactly one `reason`
- [ ] #4 `reqmd activate <ID>` sets a `retiring` rule back to `active` and removes the `reason`
- [ ] #5 `reqmd replace` refuses a `retiring` rule in `replaces` and names `reqmd activate <ID>` as the way out
- [ ] #6 `reqmd retire --later` refuses a rule that a planned rule names in `replaces`
- [ ] #7 `reqmd check` reports a `retiring` rule without a `reason` and one that has a successor which is not `discarded`
- [ ] #8 `create` and `replace` refuse a draft that is `retiring`
- [ ] #9 `docs/file-format.md`, `src/agent-instructions.md` and `README.md` describe the state and `--later`, also that `list --state active` leaves out rules that are `retiring`
<!-- AC:END -->
