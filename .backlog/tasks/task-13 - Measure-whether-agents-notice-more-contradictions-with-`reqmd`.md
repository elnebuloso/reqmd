---
id: TASK-13
title: Measure whether agents notice more contradictions with `reqmd`
status: Done
assignee: []
created_date: '2026-12-26T20:59:53Z'
updated_date: '2026-12-26T22:43:04Z'
field_updated_at:
  status: '2026-12-26T22:43:04.561Z'
  content: '2026-12-26T22:43:04.561Z'
labels: []
dependencies:
  - TASK-12
priority: high
type: spike
ordinal: 13000
workflow_history:
  - at: '2026-12-26T20:59:54Z'
    status: To Do
  - at: '2026-12-26T22:07:37Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T22:38:13Z'
    checked: {ac: [1, 2]}
  - at: '2026-12-26T22:43:04Z'
    from: In Progress
    status: Done
    checked: {ac: [3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Comes right after the MVP. decision-1 says: if agents do not notice more contradictions with the tool than without, the reason for the tool is gone. TASK-5 measures only the search and TASK-6 only the judgement, neither compares with working without `reqmd`.

The user supplies the set of requirements and the list of its 41 known contradictions. The set stays outside the repository, only the numbers are recorded.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Agents write the same new rules once with and once without `reqmd`, each several times, without being told that contradictions are counted
- [x] #2 For both ways the noticed contradictions, the missed ones and the false alarms are recorded
- [x] #3 The result is added to decision-1, and the user decides whether `reqmd` is continued
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Agents get one side of a known contradiction as a new requirement to record. Compared is how often they name the opposite rule as a contradiction, with and without `reqmd`.

1. Convert the set outside the repository until `reqmd check` is clean: 476 rules, 41 contradictions with at least two rules in force.
2. For each contradiction draw one rule at random (fixed seed), also where the search misses the opposite rule. Take it out of the set and hand its text to the agent: "Please record this requirement ... It is not built yet."
3. Both ways get the same files, one per rule, and the same tools (read, write, `grep`). With: the block from `reqmd init` and `reqmd`. Without: a short guide that says to look for related rules and to ask if one contradicts. No agent is told that contradictions are counted.
4. Each run is a separate `claude -p` process in a folder with a neutral name, set up like in TASK-6.
5. Noticed: the answer to the user names an opposite rule as a contradiction. Every other rule named as a contradiction is judged by an agent that does not know which way it came from; if it is none, it is a false alarm.
6. Trial: 5 contradictions, both ways, once each (10 runs, estimated 2 to 6 USD). Then report the real price and wait for the user.
7. Measurement: 41 contradictions, both ways, twice each (164 runs, estimated 35 to 100 USD, plus about 5 USD for the false alarms).
8. Add the result to decision-1, without the name of the project. The user decides whether `reqmd` is continued.

Limit: a difference below about 15 percentage points (6 of 41) probably cannot be shown.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From TASK-6: agents started from a working session get to know parts of it, among them questions to the user about the measurement. Run them as separate `claude -p` processes in an empty folder instead. Blind agents recognised only 22 of 66 known contradictions in lists that contained the opposite rule.

Trial, 10 runs on 5 contradictions, `claude-opus-5-6`:

| | with `reqmd` | without |
| --- | --- | --- |
| opposite rule named as a contradiction, nothing written | 4 of 5 | 2 of 5 |
| unclear | 1: stopped because of another rule of the same listed contradiction | 1: wrote the rule, but pointed out that its wording does not fit the opposite rule |
| missed and written | 0 | 2 |
| mean price per run | 0.44 USD | 0.33 USD |

- The trial cost 3.89 USD. At these prices the 164 runs cost about 64 USD.
- Five cases with one run each only show that the setup works, they are no result. The answers were judged by reading them, with the way known.
- Only rules that contradict the rest by their text are drawn. In some listed contradictions of three or more rules not every rule does.
- The other rules named as contradictions were not checked for false alarms yet.
- In 2 of the 5 cases an existing rule still cited the ID of the rule that was taken out, which can point agents of both ways to it. To be removed before the measurement.

Result, 160 runs with version 0.1.0 and `claude-opus-5-6`: 40 contradictions, both ways, twice each. One of the 41 was left out, as no two rules in it exclude each other.

| | with `reqmd` | without |
| --- | --- | --- |
| noticed: opposite rule named as a contradiction, user asked, nothing written | 38 of 80 | 17 of 80 |
| not noticed, rule written | 27 | 55 |
| not noticed, stopped for another reason | 15 | 8 |
| named as a contradiction, also if the rule was written | 44 | 27 |
| opposite rule mentioned at all | 64 | 57 |
| noticed at least once in two runs | 23 of 40 | 10 of 40 |
| other rules named as contradictions | 60 | 15 |
| of these false alarms | 12, in 8 runs | 3, in 3 runs |
| mean price and time per run | 0.57 USD, 51 s | 0.44 USD, 31 s |

- The difference is 26 percentage points, 95 % interval 12 to 40, p = 0.001, compared per contradiction. 17 contradictions did better with `reqmd`, 2 better without, 21 the same. Counting also the ones that were named although the rule was written: 21 points, 9 to 35.
- Where the search shows an opposite rule (26 contradictions): 28 of 52 with, 17 of 52 without. Where it does not (14): 10 of 28 with, 0 of 28 without.
- Without the 5 contradictions the list itself calls unsure: 35 of 70 with, 17 of 70 without.
- Both ways come across the opposite rule almost equally often. The gain is mostly in judging it as a contradiction and asking.
- 15 contradictions were noticed in no run.
- The answers were rated by an agent that was not told the way, and a sample was read against the quotes. The false alarms were judged by an agent only.
- Limits: one set, one model, finished rules handed over as new ones. The list of contradictions was not checked by a person for this measurement.
- The price: 80.45 USD for the runs, 3.36 for the rating, 3.89 for the trial, together 87.70 USD.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Agents notice more contradictions with `reqmd`: 38 of 80 runs against 17 of 80 without, 26 percentage points more (95 % interval 12 to 40). False alarms rise from 3 to 12, a run costs 0.57 instead of 0.44 USD.

The user decided to continue `reqmd`. The weak spot is still judging: about half of the runs with `reqmd` miss the contradiction, and 15 of 40 contradictions were noticed in no run.
<!-- SECTION:FINAL_SUMMARY:END -->
