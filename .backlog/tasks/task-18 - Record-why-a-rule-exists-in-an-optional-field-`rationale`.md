---
id: TASK-18
title: Record why a rule exists in an optional field `rationale`
status: Done
assignee:
  - '@claude'
created_date: '2027-01-01T21:40:09Z'
updated_date: '2027-01-01T21:43:42Z'
field_updated_at:
  status: '2027-01-01T21:41:10.916Z'
  content: '2027-01-01T21:43:42.632Z'
labels: []
dependencies: []
priority: medium
type: feature
ordinal: 18000
workflow_history:
  - at: '2027-01-01T21:40:11Z'
    status: In Progress
  - at: '2027-01-01T21:41:10Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
`reason` says why a rule no longer holds, but nothing says why it holds in the first place. That is forgotten most easily for exceptions, for rules from a law or a contract and for thresholds. In the text of the rule it blurs what the rule demands.

Reproduced with 0.10.0: `rationale` is refused as an unknown field, `reason` is refused for a rule that is `active`, and only the text takes it.

Settled with the user:

- The field is called `rationale` and is optional in every state.
- Agents only fill it in if the user or a source gives the reason. An invented one is worse than none.
- It is shown, but does not count for the ranking of `related`, so that the matches stay as they were measured.

Assumed, not confirmed by the user: no limit on the length, and IDs in it are checked like those in the `title`.

Good to know: versions up to 0.10.0 refuse a rule with this field.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A rule in any state can have a `rationale`, and `check` reports an empty one
- [x] #2 `show`, `related` and `list --full` print it, apart from the text and from `reason`
- [x] #3 It stays in the file when the state changes, and `create` takes it over from the draft
- [x] #4 The matches of `related` are the same with and without it
- [x] #5 `check` reports IDs in it that do not exist or no longer hold, and commands that end a rule name the rules whose `rationale` refers to it
- [x] #6 `docs/file-format.md`, `src/agent-instructions.md` and `README.md` are up to date, and agents are told not to invent a rationale
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Optional `rationale` in `Header`, printed by `render` between `state` and `reason`.
2. `title_mentions` becomes `mentions_in(field)`, which `check` and the notes of `change` use for the title and the rationale.
3. `related::find` stays as it is, as it only reads the title, the text and the relations.
4. Tests, then the documentation.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A rule can say in `rationale` why it exists. `show`, `related` and `list --full` print it, and it stays in the file when the rule ends.

- `related` does not search in it, so the matches stay the same.
- IDs in it are checked like those in the `title`. A rule may name what it replaces.
- The length is not limited.
- The field is either missing or has content: `rationale:` without a value, `null` and an empty text are reported. Decided by the user.
- Versions up to 0.10.0 refuse a rule with this field.

Verified with `make lint`, `cargo test` and `scripts/test-install.sh`.
<!-- SECTION:FINAL_SUMMARY:END -->
