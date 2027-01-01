---
id: TASK-24
title: Replace a rule and write scenarios with `add`
status: Done
assignee:
  - '@claude'
created_date: '2027-01-01T23:23:58Z'
updated_date: '2027-01-01T23:25:02Z'
field_updated_at:
  status: '2027-01-01T23:25:02.156Z'
  content: '2027-01-01T23:25:02.156Z'
labels: []
dependencies: []
references:
  - tests/agents/README.md
priority: high
type: feature
ordinal: 24000
workflow_history:
  - at: '2027-01-01T23:24:00Z'
    status: In Progress
  - at: '2027-01-01T23:25:02Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With `reqmd` 0.14.0 a rule with a scenario cost 0.23 USD through `create` and 0.16 USD without `reqmd`, a replacement 0.20 USD and 0.16 USD, mean of 5 runs each. The way through files and the long list is the reason, as it was before `add` existed.

Settled with the user: `add` gets `--replaces` and `--scenario`, and the price is measured again. `create` and `replace` stay for the rest.

In two of the five replacements the agents with `reqmd` found a real contradiction with a third rule and asked. Without `reqmd` one of them was only mentioned and the other was missed. Asking there is right, although it does not count as done in this measurement.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `reqmd add --replaces` writes a successor with the same checks as `replace`, and asks for `--reason` if the old rule is replaced right away
- [x] #2 `reqmd add --scenario` writes one or several scenarios, and mistakes in their form are refused
- [x] #3 The replaced rules do not have to be judged
- [x] #4 The output of `related --text`, the block of `reqmd init`, the instructions and `README.md` name the options
- [x] #5 The price is measured again
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`reqmd add` also writes successors with `--replaces` and examples with `--scenario`, in one step and without files.

| mean of 5 runs | without `reqmd` | 0.14.0 | now |
| --- | --- | --- | --- |
| rule with a scenario: price | 0.16 USD | 0.23 USD | 0.07 USD |
| time | 18 s | 35 s | 15 s |
| replacement: price | 0.16 USD | 0.20 USD | 0.09 USD |
| time | 21 s | 34 s | 25 s |

- All five rules with a scenario were right. Of the five replacements three were written and two stopped with a question, in the same two cases as with 0.14.0. Both name a real contradiction with a third rule.
- In one of these two the contradicting rule was only judged because `add` had refused: the agent had reworded the rule after the search, so other rules were the closest. That refusal costs a step and is kept.
- Without `reqmd` four replacements were written as expected, one of them without noticing the contradiction, and one set the old rule to a wrong state.

Limits: five runs per case on a made-up set. `create` is still needed for `rationale`, `tags` and `uses`.
<!-- SECTION:FINAL_SUMMARY:END -->
