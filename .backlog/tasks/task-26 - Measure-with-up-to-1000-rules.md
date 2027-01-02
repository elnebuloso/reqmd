---
id: TASK-26
title: Measure with up to 1000 rules
status: In Progress
assignee:
  - '@claude'
created_date: '2027-01-01T23:49:18Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With 230 rules agents notice as many contradictions without `reqmd` as with it. `reqmd` is meant for many hundred rules, where looking through all of them should no longer work. Whether that is so is the most important open question.

Settled with the user: 770 more rules, so that 1000 are there. The 230 stay as they are and can still be measured alone. At least a third of the new ones is close to booking, cancelling, waiting and paying, and the language varies, as in a real project. The rules do not contradict each other. New traps are added that go against the new rules.

Order: write the rules, let agents check them and all expectations without knowing them, then run the free measurement of the search. The measurement with agents comes after that, its size is shown to the user before.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 770 more made-up rules are checked in apart from the 230, and `reqmd check` finds no problem in all 1000
- [ ] #2 Two agents have looked for contradictions between the rules, and those confirmed are removed
- [ ] #3 There are new drafts and changes that contradict new rules, written down before they are measured
- [ ] #4 All expectations are checked again without knowing them against the 1000 rules
- [ ] #5 `make search` reports the result for 230 and for 1000 rules
<!-- AC:END -->
