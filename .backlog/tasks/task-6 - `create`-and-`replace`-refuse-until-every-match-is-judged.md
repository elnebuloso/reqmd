---
id: TASK-6
title: '`create` and `replace` refuse until every match is judged'
status: To Do
assignee: []
created_date: '2026-12-26T19:25:15Z'
updated_date: '2026-12-26T20:59:14Z'
field_updated_at:
  content: '2026-12-26T20:59:14.225Z'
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
- [ ] #1 `create` writes nothing while a match is unjudged, is judged `duplicate` or `contradicts`, or lacks a reason without being `unrelated`
- [ ] #2 `create` rejects `unrelated` for a rule that is linked to the draft by a relation
- [ ] #3 `replace` creates the successor and links both, with the same refusal
- [ ] #4 A new requirement gets the next ID never used before in its prefix
- [ ] #5 With the measured set of TASK-5, agents judge the full lists of the 32 findable contradictions several times with and without `unrelated`; found contradictions and false alarms are recorded, and `unrelated` stays only if agents do not miss more with it
- [ ] #6 `replace` leaves out the rules that are being replaced, every other match has to be judged
- [ ] #7 `replace` sets an old rule that is still `planned` to `replaced` at once, and refuses without a reason for that
<!-- AC:END -->
