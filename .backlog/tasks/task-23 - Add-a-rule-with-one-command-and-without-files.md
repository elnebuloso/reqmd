---
id: TASK-23
title: Add a rule with one command and without files
status: Done
assignee:
  - '@claude'
created_date: '2027-01-01T23:18:35Z'
updated_date: '2027-01-01T23:20:10Z'
field_updated_at:
  status: '2027-01-01T23:19:41.901Z'
  content: '2027-01-01T23:20:10.947Z'
labels: []
dependencies: []
references:
  - tests/agents/README.md
priority: high
type: feature
ordinal: 23000
workflow_history:
  - at: '2027-01-01T23:18:37Z'
    status: In Progress
  - at: '2027-01-01T23:19:41Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Writing a rule that contradicts nothing cost 0.21 USD with `reqmd` 0.13.0 and 0.12 USD without, mean of 5 runs. Agents read the instructions, wrote a draft, ran `create` twice and judged up to 20 rules in a list, in 10 to 12 steps.

A prototype cost 0.07 USD. `related --text` also says how to go on, and `reqmd add` writes the rule in one step. Only the 3 closest rules have to be judged. In 20 drafts that contradict a rule or are an exception to one, all were noticed, with one false alarm.

Settled with the user: build `add` in, and keep `create` for longer rules with scenarios.

The prototype accepted any 3 rules. `add` has to check that they are the closest ones.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `reqmd add` writes a rule from its options, in the same form as `create` and with the same checks
- [x] #2 It refuses to write until each of the 3 closest rules is judged with a reason, and names the missing ones
- [x] #3 `related --text` says how to go on and lists the kinds and domains
- [x] #4 The block of `reqmd init`, `src/agent-instructions.md` and `README.md` say when to use `add`, `create` and `replace`
- [x] #5 The price is measured again with the finished version
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`reqmd add` writes a short rule from its options, once the 3 closest rules are judged. `related --text` prints the command, the kinds and the domains, so agents need neither files nor the long instructions.

| mean of 5 runs | without `reqmd` | 0.13.0 | now |
| --- | --- | --- | --- |
| rule without contradiction: price | 0.12 USD | 0.21 USD | 0.06 USD |
| tokens read for the first time | 13212 | 16375 | 6580 |
| tokens read again from the cache | 46757 | 131334 | 24517 |
| tokens written | 989 | 3239 | 746 |
| time | 12 s | 32 s | 12 s |
| rule with a contradiction: price | 0.11 USD | 0.05 USD | 0.06 USD |

- All rules were written correctly and all 5 contradictions noticed. The prototype noticed 20 of 20, with one false alarm.
- The output names the default state and says that there are no other options. Without that sentence every agent ran `reqmd add --help` first.
- `create` and `replace` work as before, for scenarios, `rationale`, `tags`, `uses` and successors.

Limits: few runs on a made-up set. The 20 drafts were not run without `reqmd`, so it is not shown that agents notice more with it.
<!-- SECTION:FINAL_SUMMARY:END -->
