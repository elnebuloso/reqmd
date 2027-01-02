---
id: TASK-26
title: Measure with up to 1000 rules
status: Done
assignee:
  - '@claude'
created_date: '2027-01-01T23:49:18Z'
updated_date: '2027-01-02T00:09:56Z'
field_updated_at:
  status: '2027-01-02T00:09:56.877Z'
  content: '2027-01-02T00:09:56.877Z'
labels: []
dependencies: []
references:
  - tests/agents/results.md
priority: high
type: feature
ordinal: 26000
workflow_history:
  - at: '2027-01-01T23:49:20Z'
    status: In Progress
  - at: '2027-01-02T00:09:56Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With 230 rules agents notice as many contradictions without `reqmd` as with it. `reqmd` is meant for many hundred rules, where looking through all of them should no longer work. Whether that is so is the most important open question.

Settled with the user: 770 more rules, so that 1000 are there. The 230 stay as they are and can still be measured alone. At least a third of the new ones is close to booking, cancelling, waiting and paying, and the language varies, as in a real project. The rules do not contradict each other. New traps are added that go against the new rules.

Order: write the rules, let agents check them and all expectations without knowing them, then run the free measurement of the search. The measurement with agents comes after that, its size is shown to the user before.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 770 more made-up rules are checked in apart from the 230, and `reqmd check` finds no problem in all 1000
- [x] #2 Two agents have looked for contradictions between the rules, and those confirmed are removed
- [x] #3 There are new drafts and changes that contradict new rules, written down before they are measured
- [x] #4 All expectations are checked again without knowing them against the 1000 rules
- [x] #5 `make search` reports the result for 230 and for 1000 rules
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`tests/search/more` has 770 more rules, 16 drafts that contradict them and its own `config.yaml`, `tests/agents/changes-more.json` has 16 changes. `make search` reports the result for 230 and for 1000 rules.

- Two agents found 95 pairs that could contradict and 46 duplicates, 35 of the pairs among the 230. Those in the 770 were corrected or replaced, and checked once more. Some that only collide when read very strictly remain.
- All 99 expectations were named by an agent that did not know them.
- What agents get in a list of 30:

| | 230 rules | 1000 rules |
| --- | --- | --- |
| new rule | 55 of 55 | 54 of 55 |
| new rule against one of the 770 | | 18 of 18 |
| changed rule with a hidden contradiction | 24 of 24 | 19 of 24 |

- The tests are built with light optimisation now, as the measurement took 25 seconds without it and takes 5 with it.

Next: improve the search for changed rules, then measure with agents.
<!-- SECTION:FINAL_SUMMARY:END -->
