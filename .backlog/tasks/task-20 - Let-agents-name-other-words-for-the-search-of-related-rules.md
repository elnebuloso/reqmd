---
id: TASK-20
title: Let agents name other words for the search of related rules
status: Done
assignee:
  - '@claude'
created_date: '2027-01-01T22:16:38Z'
updated_date: '2027-01-01T22:22:32Z'
field_updated_at:
  status: '2027-01-01T22:22:32.959Z'
  assignee: '2027-01-01T22:20:24.460Z'
  content: '2027-01-01T22:22:32.959Z'
labels: []
dependencies: []
references:
  - tests/search/results.md
priority: high
type: feature
ordinal: 20000
workflow_history:
  - at: '2027-01-01T22:16:40Z'
    status: To Do
  - at: '2027-01-01T22:20:24Z'
    from: To Do
    status: In Progress
  - at: '2027-01-01T22:22:32Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The search compares words, so it misses rules that say the same in other words: in the made-up set only 3 of 10 such rules are found. An agent that writes a draft can name the other words itself.

Settled with the user: the agent passes the words to the search, such as `reqmd related draft.md --also "voucher, cash, payout"`. No glossary in `config.yaml` and no language model inside `reqmd`.

Measured with a prototype that added the words to the text of the draft, without changing the ranking. Two agents with different models named 5 to 10 words per draft. They saw only the drafts and `config.yaml`, neither the rules nor the expectations:

| | today | agent A | agent B |
| --- | --- | --- | --- |
| expected rules in the first 20 | 44 of 55 | 55 | 54 |
| in the first 5 | 35 | 53 | 50 |
| other words | 3 of 10 | 10 | 9 |
| held back | 17 of 19 | 19 | 19 |

No rule that is found today was lost. Listing the matches of the draft and of the words one after the other found 55 of 55 with both, but left the first 5 at 35, so the words are simply added.

Limit: the rules use common terms that are easy to guess. Projects with a vocabulary of their own will gain less.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `related`, `create` and `replace` take other words and search for them together with the draft
- [x] #2 The words are not written into the rule
- [x] #3 The second run of `create` and `replace` searches with the same words as the first
- [x] #4 `make search` reports the result with and without the words, which are recorded with the drafts
- [x] #5 `src/agent-instructions.md` says which words to name, and `README.md` and `docs/file-format.md` are up to date
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. `--search-words` is required in `CreateArgs` and optional for `related`. An empty value is refused.
2. `related::find` adds the words to the query of the ranking only, not to the text that decides which rules are direct neighbours.
3. `tests/search/drafts.yaml` gets the words of agent B, the weaker of the two measured. `results.md` shows both ways.
4. Tests, instructions, README.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`create` and `replace` demand other names for the things in the draft with `--search-words`, `related` allows them. They are added to the search and stored nowhere.

- In the made-up set 54 of 55 expected rules are among the 20 matches instead of 44, and 50 instead of 35 among the first 5. Rules in other words: 9 of 10 instead of 3.
- The recorded words are those of the weaker of two agents, which saw neither the rules nor the expectations.
- Breaking: `create` and `replace` without the option fail. The error comes from the argument parser and names the option, `--help` explains it.
- `reqmd` checks only that there is a word, not whether the words are any good.
- `docs/file-format.md` needed no change, as the format stays the same.

Not measured: whether agents name equally good words in their daily work, and whether they recognise more contradictions.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2027-01-01T22:16:40Z by @claude

> Do `create` and `replace` demand the words or only allow them?

Answered 2027-01-01T22:20:22Z by @claude

> They demand them: an agent would not notice that it forgot the words, as it gets 20 matches anyway. `related` only allows them. The option is called `--search-words`, as `--also` sounds as if something was added to the rule. The words are not stored anywhere. Decided by the user.
<!-- SECTION:QUESTIONS:END -->
