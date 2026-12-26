---
id: TASK-6
title: '`create` and `replace` refuse until every match is judged'
status: To Do
assignee: []
created_date: '2026-12-26T19:25:15Z'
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

**Proposed flow:** `reqmd create draft.md` prints the matches and writes a list to fill in. The agent judges each match with one sentence of reasoning: `compatible`, `duplicate` or `contradicts`. `reqmd create draft.md --review <list>` searches again and writes only if every match is `compatible`. A `duplicate` names the other ID instead of repeating the rule, a `contradicts` is a question for the user.

The same holds for `replace` and for changing the text of a rule. The tool sees that something was judged, not that the judgement is right.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `create` writes nothing while a match is unjudged, lacks a reason, or is judged `duplicate` or `contradicts`
- [ ] #2 `replace` creates the successor and links both, with the same refusal
- [ ] #3 Changing the text of an existing rule goes through the same review
- [ ] #4 A new requirement gets the next ID never used before in its prefix
<!-- AC:END -->
