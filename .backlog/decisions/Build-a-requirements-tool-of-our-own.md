---
updated_date: '2026-12-26T22:43:04Z'
id: decision-1
title: Build a requirements tool of our own
date: '2026-12-26T19:51:00Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Coding agents write most requirements and most code. A project then collects hundreds of rules, and a new one easily contradicts an old one nobody thought of. In one real set, 35 of 45 known contradictions lay between different files.

Such a set describes what the whole system does today. Tasks and plans are managed elsewhere, so the tool is only about requirements.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
We build `reqmd`. Its core is the moment a rule is written: it shows the existing rules about the same thing, and nothing is written until each of them is judged. Whether two rules contradict each other is judged by an agent or a person, not by the tool.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
- We maintain a tool of our own. It stays small: no user interface, no MCP server and no importers in the MVP.
- Worth taking over: the file format and fast search of Requiem, and printing a whole area at once as Doorstop does.
- If agents do not notice more contradictions with it than without, the reason for the tool is gone.

Measured in December 2026 with version 0.1.0 in a real set of 476 rules: 40 known contradictions, 160 agent runs. Agents noticed the contradiction and asked before writing in 38 of 80 runs with `reqmd` and in 17 of 80 without. The difference is 26 percentage points (95 % interval 12 to 40). Without `reqmd` they had the same files and a short guide that told them to look for contradictions. So agents do notice more with it. Even with `reqmd`, about half of the runs miss the contradiction. A run costs 0.57 instead of 0.44 USD.

The user decided after this measurement to continue `reqmd`.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
- **Spec Kit** describes one change with its spec, plan and tasks, not the whole system, and brings a second task list. It does not compare specs with each other.
- **OpenSpec** keeps lasting specs, but checks only a single change in itself and the form of the files.
- **Requiem** (Rust, Markdown with frontmatter) came closest and is fast. It allows only parents and children without cycles, while rules often limit each other. Of 1127 references in a real set, 175 would have been lost. It calls itself not ready for production.
- **`twuerfl/req`** (Rust) is made for safety-critical systems with levels of requirements. It rejects states it does not know and did not find tests that name IDs of our form.
- **Doorstop** (Python) is mature, but also refuses cycles and has no search for related rules.

Requiem, `twuerfl/req` and Doorstop were tried out in December 2026, `twuerfl/req` only with small examples.
<!-- SECTION:ALTERNATIVES:END -->

