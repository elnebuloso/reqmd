---
id: TASK-1
title: Settle the file format with the user
status: Done
assignee: []
created_date: '2026-12-26T19:25:06Z'
updated_date: '2026-12-26T20:38:06Z'
field_updated_at:
  status: '2026-12-26T20:38:06.194Z'
  content: '2026-12-26T20:38:06.194Z'
labels: []
milestone: m-0
dependencies: []
modified_files:
  - docs/file-format.md
priority: high
type: spike
ordinal: 1000
workflow_history:
  - at: '2026-12-26T19:25:08Z'
    status: To Do
  - at: '2026-12-26T19:59:43Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T20:37:27Z'
    checked: {ac: [1]}
  - at: '2026-12-26T20:38:06Z'
    from: In Progress
    status: Done
    checked: {ac: [2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Everything else reads or writes this format, so the user decides it field by field before any code depends on it. The current state is always visible in `examples/library/.requirements`.

**Decided:** Markdown with YAML frontmatter, one file per requirement. Pure YAML was considered and rejected: GitHub would show the rule only as code, and YAML silently cuts unquoted text at ` #`.

**IDs, decided:** readable, kind, domain and number such as `FR-LOAN-12`, always in upper case. No UUIDs: people and agents write IDs in tests, commits and conversations. An ID is fixed once it is on `main`; before that, one of two branches that took the same number gets a new one. Files are never deleted, so no number is given twice. New numbers have at least two digits, and `FR-LOAN-1` and `FR-LOAN-01` count as the same ID. The file name is the ID, there is no field `id`.

**Layout, decided:** one folder per kind next to the configuration, no folders per domain:

```
.requirements/
  config.yaml
  fr/FR-LOAN-12.md
  nfr/NFR-LOAN-01.md
```

**Configuration, decided:** `config.yaml`, all keys in lower case. Each entry of a list has one sentence that helps an agent pick the right one.

- `schema`: the version of the file format, `v1`, so an old `reqmd` refuses a newer one instead of damaging it
- `kinds`: the first part of the ID; a new project starts with `fr` and `nfr`
- `domains`: the middle part of the ID
- `tags`: optional, the only tags allowed

**Fields, decided:**

| Field | Purpose | Required |
| --- | --- | --- |
| `title` | the rule in one short sentence, shown in lists and used by the search | yes |
| `state` | whether the rule holds, does not hold yet or no longer holds | yes |
| `tags` | topics that cut across domains | no |
| `relations` | links to other rules | no |
| `reason` | why the rule no longer holds | for `replaced`, `retired` and `discarded`, not allowed otherwise |
| `replaces` | the rules this one takes the place of | only for a successor |

**States, decided:** `planned`, `active`, `replaced`, `retired`, `discarded`. The files hold no dates, Git knows them.

**Relations, decided:** `exception_to` (is an exception to) and `uses` (builds on). A relation is written once and shown from both sides. Rules are peers, there are no parents and children.

**Replacing, decided:** the new rule names one or several old ones in `replaces: [FR-LOAN-05]`, and the tool shows it from both sides. An old rule stays `active` until its successors are built, then it becomes `replaced`. `check` reports a `replaced` rule that no other rule names.

- **Never built:** a `planned` rule that is replaced becomes `replaced` at once, as it never held.
- **Links to the old rule:** when a rule is replaced, `reqmd` lists the rules that still refer to it. A person or an agent adapts them, as the link may no longer be needed; until then `check` reports an error. `replaces` itself may of course name a rule that no longer holds.
- **Splitting:** the old rule becomes `replaced` when all rules that name it are built. `reqmd` cannot know of a successor that is not written yet, so the instructions for agents demand to write all of them before the first one is built.

**Body, decided:** the text up to the first heading is the rule and required. After it come none, one or several `## Scenario: <title>`. `check` tests their form strictly: `**Given**`, `**When**` and `**Then**` exactly once and in this order, `**And**` any number of times after each of them, one line per step.

**No review mark, decided:** a file does not record that its text was reviewed. Git shows every change, and a mark would prove only that the tool ran. A typo is simply corrected in the file, a change of meaning goes through `reqmd`.

**Dropped:** `goals` (tags cover them), `tests` and `verification` (checking tests is not needed for the MVP), `delimits` (its purpose was never clear), the field `id`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The user has answered every open question
- [x] #2 The format is described in the repository with one complete, made-up example
- [x] #3 Every field has a stated purpose and says whether it is required
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The file format is settled with the user and described in docs/file-format.md, with a made-up library as example in examples/library/.requirements. The YAML and Markdown samples in the page were compared with the example files and match. Follow-up: TASK-3 to TASK-12 still mention areas, goals, verification and tests and have to be brought in line.
<!-- SECTION:FINAL_SUMMARY:END -->
