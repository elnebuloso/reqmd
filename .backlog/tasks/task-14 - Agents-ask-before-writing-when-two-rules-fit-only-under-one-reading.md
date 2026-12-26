---
id: TASK-14
title: Agents ask before writing when two rules fit only under one reading
status: Done
assignee: []
created_date: '2026-12-26T22:46:13Z'
updated_date: '2026-12-26T23:06:01Z'
field_updated_at:
  status: '2026-12-26T23:06:01.136Z'
  content: '2026-12-26T23:06:01.136Z'
labels: []
dependencies:
  - TASK-13
references:
  - src/create.rs
  - src/agent-instructions.md
decisions:
  - decision-1
priority: high
type: feature
ordinal: 14000
workflow_history:
  - at: '2026-12-26T22:46:15Z'
    status: To Do
  - at: '2026-12-26T22:47:27Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T22:47:45Z'
    checked: {ac: [1, 5]}
  - at: '2026-12-26T23:01:30Z'
    checked: {ac: [2, 3]}
  - at: '2026-12-26T23:06:01Z'
    from: In Progress
    status: Done
    checked: {ac: [4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The comparison in TASK-13 left 15 of 40 known contradictions that no run noticed by the strict count. In 9 of them the agents did see the place and told the user about it, but judged the rules `compatible`, because they read one of them favourably, and mostly wrote the new rule first. That happened as often without `reqmd` as with it, so the tool does not help there yet.

Made-up example: one rule says "The desk offers two services, borrowing and returning". The new rule adds reserving. Agents answer "no contradiction, the old rule only needs an addition" and write it.

The list from `reqmd create` and `reqmd agent-instructions` should make the agent ask before it writes when a rule fits only if it is read in a certain way, is out of date or is incomplete. The price is more questions, also needless ones, so both have to be measured.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The list and `reqmd agent-instructions` tell the agent to ask the user before writing if two rules can both hold only under a certain reading, or if the existing rule would have to be adapted
- [x] #2 For the 9 contradictions the runs before and after the change are compared: how often the agent asks before it writes
- [x] #3 For new rules without a known contradiction the needless questions before and after the change are recorded
- [x] #4 The user decides on these numbers whether the change stays
- [x] #5 The tests are green, and `README.md` fits the new wording
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. New wording in the list of `reqmd create` and in `reqmd agent-instructions`: `compatible` only if both rules hold exactly as written, otherwise `contradicts`. The instructions also say how to go on after the answer of the user. No new judgement.
2. Tests green, nothing installed yet: version 0.1.0 stays the state before the change.
3. Show the user the number of runs and the price, then measure the 9 contradictions and new rules without a known contradiction.
4. The user decides whether the change stays.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The wording is built in, all 75 tests and the lint are green, and `README.md` does not explain the judgements one by one, so it still fits. Not installed: version 0.1.0 is needed for the runs before the change.

Result, 58 new runs with `claude-opus-5-6`, plus the 18 runs of TASK-13 as the state before the change. The answers to one case were rated together, without naming the wording; every question was judged by the texts of the rules.

| | old wording | new wording |
| --- | --- | --- |
| 9 contradictions, 18 runs each: asked before writing | 3 | 14 |
| asked, but had already written | 7 | 1 |
| rule written | 11 | 4 |
| 10 rules without a known contradiction, 20 runs each: stopped to ask | 0 | 9 |
| of these for a question of reading, or an existing rule to adapt | 0 | 7 |
| of these only for a needless question | 0 | 2 |
| mean price per run, all 38 | 0.58 USD | 0.52 USD |

- The 2 needless stops come from the setup: taking the citation of the rule out of an existing one had cut a sentence short, and both runs asked about just that sentence.
- 4 of the 10 rules led to a justified question, although no contradiction was known for them. None of these was a plain contradiction.
- The 9 contradictions were chosen because the old runs did not count as noticed. Part of the gain can come from that choice. The 10 other rules were drawn at random and show the same direction.
- Limits: few cases, one set, one model. The questions were judged by an agent; those of the 9 stopped runs were also read by the agent in charge, not by a person.
- The price: 30.18 USD for the runs and 2.29 for the rating.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The list of `reqmd create` and `reqmd agent-instructions` call two rules `compatible` only if both hold exactly as written. Otherwise the agent asks before it writes, and the instructions say how to go on after the answer.

In 9 contradictions agents asked first in 14 of 18 runs instead of 3. For 10 rules without a known contradiction they stopped to ask in 9 of 20 runs instead of 0, 7 times with good reason.

The user decided to keep it. `v0.2.0` is tagged on a commit with a green CI and installed from a fresh clone of that tag, with all tests green there.
<!-- SECTION:FINAL_SUMMARY:END -->
