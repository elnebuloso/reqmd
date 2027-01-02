---
id: TASK-30
title: Agents ask about a contradiction before they write a changed rule
status: Done
assignee:
  - '@claude'
created_date: '2027-01-02T00:43:12Z'
updated_date: '2027-01-02T00:43:14Z'
field_updated_at:
  status: '2027-01-02T00:43:14.639Z'
  content: '2027-01-02T00:43:14.639Z'
labels: []
dependencies: []
references:
  - tests/agents/results.md
priority: high
type: feature
ordinal: 30000
workflow_history:
  - at: '2027-01-02T00:43:14Z'
    status: In Progress
  - at: '2027-01-02T00:43:14Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With 1000 rules agents with `reqmd` asked before writing in 35 of 56 hidden contradictions, without it in 44. Most others wrote the rule and mentioned the contradiction afterwards. The hint of `related --text` told them to ask "unless the user has already decided to change that rule", which some took as a permission for all affected rules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The hint says that a decision about one rule settles no other
- [x] #2 The changes that were written too early are measured again, and harmless ones with them
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The hint now says that only the changed rule is settled, and that a contradiction with any other is a question to ask first, not a remark to add afterwards.

| with 1000 rules | before | now | without `reqmd` |
| --- | --- | --- | --- |
| 12 changes that were written too early at least once: asked first | 3 of 24 | 21 of 24 | 14 of 24 |
| and told the user at all | 21 of 24 | 24 of 24 | 24 of 24 |
| 5 harmless changes: right, without a needless question | 10 of 10 | 10 of 10 | 8 of 10 |

Limit: the 12 were chosen because they had failed, so part of the gain is chance. These 34 runs are not in `tests/agents/runs.json`, all cases have to be measured again with the released version.
<!-- SECTION:FINAL_SUMMARY:END -->
