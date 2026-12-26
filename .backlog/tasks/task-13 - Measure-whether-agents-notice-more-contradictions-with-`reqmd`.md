---
id: TASK-13
title: Measure whether agents notice more contradictions with `reqmd`
status: To Do
assignee: []
created_date: '2026-12-26T20:59:53Z'
updated_date: '2026-12-26T21:42:52Z'
field_updated_at:
  content: '2026-12-26T21:42:52.926Z'
labels: []
dependencies:
  - TASK-12
priority: high
type: spike
ordinal: 13000
workflow_history:
  - at: '2026-12-26T20:59:54Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Comes right after the MVP. decision-1 says: if agents do not notice more contradictions with the tool than without, the reason for the tool is gone. TASK-5 measures only the search and TASK-6 only the judgement, neither compares with working without `reqmd`.

The user supplies the set of requirements and the list of its 41 known contradictions. The set stays outside the repository, only the numbers are recorded.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Agents write the same new rules once with and once without `reqmd`, each several times, without being told that contradictions are counted
- [ ] #2 For both ways the noticed contradictions, the missed ones and the false alarms are recorded
- [ ] #3 The result is added to decision-1, and the user decides whether `reqmd` is continued
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From TASK-6: agents started from a working session get to know parts of it, among them questions to the user about the measurement. Run them as separate `claude -p` processes in an empty folder instead. Blind agents recognised only 22 of 66 known contradictions in lists that contained the opposite rule.
<!-- SECTION:NOTES:END -->
