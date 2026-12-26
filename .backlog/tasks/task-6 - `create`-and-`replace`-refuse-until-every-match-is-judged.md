---
id: TASK-6
title: '`create` and `replace` refuse until every match is judged'
status: Done
assignee: []
created_date: '2026-12-26T19:25:15Z'
updated_date: '2026-12-26T21:49:24Z'
field_updated_at:
  status: '2026-12-26T21:42:52.715Z'
  content: '2026-12-26T21:49:24.886Z'
labels: []
milestone: m-0
dependencies:
  - TASK-5
  - TASK-4
priority: high
type: feature
ordinal: 6000
workflow_history:
  - at: '2026-12-26T19:25:17Z'
    status: To Do
  - at: '2026-12-26T21:32:03Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T21:33:11Z'
    checked: {ac: [1, 2, 3, 4, 6, 7]}
  - at: '2026-12-26T21:42:52Z'
    from: In Progress
    status: Done
    checked: {ac: [5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Decided: nothing is written while a match of `related` is not judged. A mere hint is easily skipped.

**Flow:** `reqmd create draft.md` prints the matches and writes a list to fill in, with every judgement left empty. The agent gives each match one of four judgements:

| Judgement | Meaning | Reason |
| --- | --- | --- |
| `compatible` | both rules can hold at the same time | one sentence that says why |
| `unrelated` | the two rules can never concern the same situation; in doubt it is `compatible` | none |
| `duplicate` | the rule exists already, names the other ID | one sentence |
| `contradicts` | both cannot hold, a question for the user | one sentence |

`reqmd create draft.md --review <list>` searches again and writes only if every match is `compatible` or `unrelated`. A rule that is linked to the draft by a relation cannot be `unrelated`.

The same holds for `replace`. The tool sees that something was judged, not that the judgement is right.

**Why `unrelated`:** the search always returns 20 matches, even if few fit. Without it, an agent has to invent a reason for rules that have nothing to do with the new one. That this leads to empty phrases is a guess.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `create` writes nothing while a match is unjudged, is judged `duplicate` or `contradicts`, or lacks a reason without being `unrelated`
- [x] #2 `create` rejects `unrelated` for a rule that is linked to the draft by a relation
- [x] #3 `replace` creates the successor and links both, with the same refusal
- [x] #4 A new requirement gets the next ID never used before in its prefix
- [x] #5 With the measured set of TASK-5, agents judge the full lists of the 32 findable contradictions several times with and without `unrelated`; found contradictions and false alarms are recorded, and `unrelated` stays only if agents do not miss more with it
- [x] #6 `replace` leaves out the rules that are being replaced, every other match has to be judged
- [x] #7 `replace` sets an old rule that is still `planned` to `replaced` at once, and refuses without a reason for that
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. `reqmd create <draft> --prefix FR-LOAN [--review <list>]` and `reqmd replace` with `--reason`; the draft names the old rules in `replaces`
2. Everything is checked against the state as it would be afterwards before the first file is written
3. To be judged are the 20 best matches and the direct neighbours
4. Tests for every refusal, that nothing was written, and for the state of the old rules
5. Measure `unrelated` with 18 agent runs: with and without, 3 repetitions, 3 agents with 11 lists each
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Result for #5: 18 agent runs judged the full lists of the 33 findable contradictions, each run 11 drafts with 20 rules. Counted is a contradiction if at least one known opposite rule was judged `contradicts`.

| Runs | with `unrelated` | without |
| --- | --- | --- |
| rounds 1 and 2, agents had a hint | 41 of 66 | 40 of 66 |
| round 3, agents knew nothing | 12 of 33 | 10 of 33 |
| other rules judged `contradicts`, all rounds | 21 | 18 |
| words written as reasons, all rounds | 26864 | 30195 |

- **`unrelated` stays:** agents did not miss more with it. It hit one known contradiction in two runs, which all runs without it missed as well. About 23 % of the rules were judged `unrelated`.
- **Not blind in rounds 1 and 2:** the agents were started from the working session, which passed on that the lists hold 33 known contradictions and what the measurement is about. Round 3 therefore ran as separate processes without that session.
- **Blind agents see only about a third** of the contradictions although the opposite rule is right in front of them. Rounds 1 and 2 also differed in their setup, so how much of the gap comes from the hint is not known. 12 of the 33 were never recognised in any run.
- **Limits:** few runs, 11 lists in a row per agent, finished rules instead of fresh drafts. Other rules judged `contradicts` were not checked, some may be real.

Follow-up, a stricter guide in the list: the agent first names a concrete case in which both rules apply and what each demands in it, and `contradicts` holds even for a rare case. Measured with six blind runs, set up like round 3:

| Blind runs | known contradictions recognised | other rules judged `contradicts` | words as reasons per run |
| --- | --- | --- | --- |
| guide as built | 22 of 66 | 6 | 3580 |
| stricter guide | 36 of 66 | 43 | 5189 |

The other rules judged `contradicts` all name a concrete case. Many are about which of two checks comes first. Whether they are real was not checked. Not built yet, the user decides.

Decided by the user: the stricter guide is built in. A missed contradiction costs more than an extra question.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`reqmd create` and `reqmd replace` write a rule only after every match and direct neighbour is judged in a list. `--prefix` gives kind and domain, `replace` takes the old rules from `replaces` in the draft and needs `--reason` if one becomes `replaced` right away. Everything is checked before the first file is written.

`unrelated` stays after the measurement. The same measurement shows that judging is the weak spot: without a hint, agents recognised only about a third of the contradictions.
<!-- SECTION:FINAL_SUMMARY:END -->
