---
id: m-0
title: "MVP"
---

## Description

`reqmd` manages the requirements of a project as Markdown with frontmatter, one file per requirement, under `.requirements`. It is a Rust command line tool built for coding agents.

**Why:** other tools store and link requirements well. What they lack is help at the moment a new rule is written: which existing rules are about the same thing, and does the new one contradict them?

**Done when:** a project with several hundred existing requirements can keep them in `reqmd`, and an agent can find, write, change and check them with the instructions `reqmd` prints itself.

**Not in the MVP:** MCP server, user interface, importers for other tools, publishing to crates.io or as a GitHub release.
