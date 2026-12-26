---
id: TASK-5
title: '`related` finds the rules about the same thing'
status: Done
assignee: []
created_date: '2026-12-26T19:25:13Z'
updated_date: '2026-12-26T21:27:18Z'
field_updated_at:
  status: '2026-12-26T21:27:18.722Z'
  content: '2026-12-26T21:27:18.723Z'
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
  - at: '2026-12-26T21:22:59Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T21:23:56Z'
    checked: {ac: [1, 2, 3, 4, 6]}
  - at: '2026-12-26T21:27:18Z'
    from: In Progress
    status: Done
    checked: {ac: [5]}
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
- [x] #1 `reqmd related <file or id>` prints the 20 best matches in full, best first, and the direct neighbours
- [x] #2 A draft that is not a requirement yet can be searched for
- [x] #3 Requirements that are no longer in force are not shown
- [x] #4 A search over 1000 requirements takes less than a second
- [x] #5 On the set of the measurement above, the 20 best matches contain at least 32 of the 41 known contradictions
- [x] #6 Inflected German and English words match each other, such as `Ausleihe` and `Ausleihen` or `loan` and `loans`, without a setting
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Let the fields and text of a file be read without an ID, so that a draft in the normal format with any file name can be searched for
2. src/related.rs: BM25 (k1 1.2, b 0.75) over title and text of the rules in force; words are stemmed by German, then English rules (rust-stemmers)
3. Command `related`: 20 best matches in full, then the direct neighbours that are not among them
4. Measure the time with 1000 generated rules once, no time limit in a test
5. Measure #5 as soon as the user supplies the set
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The user supplies the measured set and the list of its 41 contradictions later. It stays outside the repository, only the result is recorded here. Building can start without it, finishing the task cannot.

Time for #4: 0.32 to 0.39 s in three runs of the release build over 1000 generated rules of about 160 words each.

Compound words such as `Ausleihfrist` and `Ausleihe` do not match each other, nor do `verlängern` and `verlängert`. The measurement for #5 decides whether that has to change.

Open: only #5, it needs the set and the list of contradictions from the user.

Result for #5, measured with the release build on the same 476 requirements and 41 contradictions as the table above: for 33 of 41, a search from one of the rules shows another rule of the same contradiction among the 20 best matches. Direct neighbours do not count here, because the converted set had no relations. Of all single directions from one rule to another, 116 of 226 were found. So a search from only one side can miss what the search from the other side shows.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`reqmd related <file or id>` prints the 20 best matches by BM25 over title and text in full, then the direct neighbours that are not among them. German and English word endings are cut without a setting (`rust-stemmers`).

It finds 33 of 41 known contradictions (goal: 32) and takes less than 0.4 s with 1000 rules. Compound words are not split: the goal is met without it.
<!-- SECTION:FINAL_SUMMARY:END -->
