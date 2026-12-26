---
id: TASK-1
title: Settle the file format with the user
status: To Do
assignee: []
created_date: '2026-12-26T19:25:06Z'
updated_date: '2026-12-26T19:41:10Z'
field_updated_at:
  content: '2026-12-26T19:41:10.680Z'
labels: []
milestone: m-0
dependencies: []
priority: high
type: spike
ordinal: 1000
workflow_history:
  - at: '2026-12-26T19:25:08Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Everything else reads or writes this format, so the user decides it field by field before any code depends on it.

**Decided:** Markdown with frontmatter, one file per requirement. The rule and its scenarios stay free text. `goal` names the one aim a rule serves, from a short fixed list each project defines. Relations are peers with a kind and a direction, not parents and children: `exception_to`, `uses`, `delimits` ("for X, Y applies"). A relation is written once and shown from both sides.

**IDs, decided:** readable, a prefix and a number such as `FR-LOAN-12`, never given twice and never renamed. No UUIDs: people and agents write IDs in tests, commits and conversations. The file is named after the ID, so two branches that take the same number conflict in Git when they are merged, and one of them gets a new number.

**Layout, decided:** one folder per kind of requirement next to the configuration, no folders per area:

```
.requirements/
  config.yml
  fr/FR-LOAN-12.md
  nfr/NFR-LOAD-01.md
```

The folder is the first part of the ID in lower case. The same ID always lands in the same folder, so two branches that give it twice still conflict in Git.

**Configuration, decided:** YAML, not TOML. The frontmatter is YAML already, so one syntax and one parser are enough. `config.yml` holds five entries:

- `format`: the version of the file format, so an old `reqmd` refuses a newer one instead of damaging it
- `kinds`: the first part of the ID
- `areas`: the middle part of the ID, each with one sentence on what belongs there, so an agent picks the right one and `check` finds a mistyped one
- `goals`: each with one sentence
- `tags`: each with one sentence

**Kinds, decided:** a new project starts with `FR` and `NFR`. They are set in the configuration, so a project with other abbreviations keeps its IDs.

**Goals, decided:** `reqmd` brings none; each project lists its own in `config.yml`, as general ones such as "quality" fit every rule and say nothing. Every rule that is `planned` or `active` names exactly one of them, the most important. `check` reports a goal that is not listed. A project that lists no goals does not use the field. The instructions for agents say what makes a good goal and advise about seven at most.

**Tags, decided:** `tags` is optional and names topics that cut across areas, such as deletion or permissions. The project lists the allowed ones in `config.yml`, each with one sentence, and `check` reports any other: with free tags, `delete` and `deletion` soon stand side by side. A tag does not repeat the area.

**States, decided:** `planned`, `active`, `replaced`, `retired`, `discarded`, a plain enum. `retired` and `discarded` require a field `reason`.

**Replacing, decided:** the new rule names the old one in `replaces: [FR-LOAN-12]`, and the tool shows it from both sides. One rule can be split into several, and several merged into one. The old rule stays `active` until all its successors are built, then the tool sets it to `replaced`. The successors together restate everything of the old rule that still holds; the tool cannot check that, so the instructions for agents demand it.

**Draft to talk about:**

```markdown
---
id: FR-LOAN-12
title: A reserved book cannot be extended
state: active
goal: fair-access
relations:
  exception_to: [FR-LOAN-03]
reviewed: 3f9a1c
---
A reader MUST NOT extend a loan while someone else has reserved the book.

## Scenario: reserved by another reader
- **Given** ...
```

**Open questions**

7. **What does `reviewed` hold?** Recommendation: a short hash of title and text, ignoring spaces and line breaks, so that formatting a file does not count as a change. State, goal, tags and relations are not part of it.
8. **How do measurable requirements look, such as response times?** Recommendation: the same file with another ID prefix, no fields of their own.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The user has answered every open question
- [ ] #2 The format is described in the repository with one complete, made-up example
- [ ] #3 Every field has a stated purpose and says whether it is required
<!-- AC:END -->
