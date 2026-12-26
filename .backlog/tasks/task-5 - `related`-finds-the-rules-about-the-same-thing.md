---
id: TASK-5
title: '`related` finds the rules about the same thing'
status: To Do
assignee: []
created_date: '2026-12-26T19:25:13Z'
updated_date: '2026-12-26T20:51:57Z'
field_updated_at:
  content: '2026-12-26T20:51:57.605Z'
labels: []
milestone: m-0
dependencies:
  - TASK-3
priority: high
type: feature
ordinal: 5000
workflow_history:
  - at: '2026-12-26T19:25:15Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The core of the tool. A measurement on a real set of 476 requirements with 41 known contradictions compared ways to get from one rule to another one it contradicts:

| Method | Rules shown | Contradictions hit |
| --- | --- | --- |
| direct references | 1 | 8 of 41 |
| same file | 25 | 20 of 41 |
| weighted word search (BM25) over title and text | 20 | 32 of 41 |

So the search ranks by words, and relations only add the direct neighbours. Compound words and inflection matter in languages such as German; the measurement cut common endings.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `reqmd related <file or id>` prints the 20 best matches in full, best first, and the direct neighbours
- [ ] #2 A draft that is not a requirement yet can be searched for
- [ ] #3 Requirements that are no longer in force are not shown
- [ ] #4 A search over 1000 requirements takes less than a second
- [ ] #5 On the set of the measurement above, the 20 best matches contain at least 32 of the 41 known contradictions
- [ ] #6 Inflected German and English words match each other, such as `Ausleihe` and `Ausleihen` or `loan` and `loans`, without a setting
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The user supplies the measured set and the list of its 41 contradictions later. It stays outside the repository, only the result is recorded here. Building can start without it, finishing the task cannot.
<!-- SECTION:NOTES:END -->
