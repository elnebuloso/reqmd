---
id: TASK-2
title: Set up the Rust project with build, tests and local installation
status: In Progress
assignee: []
created_date: '2026-12-26T19:25:08Z'
updated_date: '2026-12-26T20:41:06Z'
field_updated_at:
  status: '2026-12-26T20:41:06.870Z'
  content: '2026-12-26T20:41:06.870Z'
labels: []
milestone: m-0
dependencies: []
priority: high
type: chore
ordinal: 2000
workflow_history:
  - at: '2026-12-26T19:25:10Z'
    status: To Do
  - at: '2026-12-26T20:41:06Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The base for all other tasks. `make` targets cover build, test, lint and installing the command on this machine, so that every project here can run `reqmd`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `make build`, `make test` and `make lint` work and are listed by `make help`
- [ ] #2 `make install` installs `reqmd` for the user, but only after lint and tests passed
- [ ] #3 GitHub Actions runs lint and tests on every push
- [ ] #4 `reqmd --version` prints the version
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add Cargo.toml, src/main.rs with clap for --version and --help, .gitignore
2. Add the Makefile with help, build, test, lint and install; install depends on lint and test
3. Add the GitHub Actions workflow that runs make lint and make test on every push
4. Verify locally, including that a failing test stops make install, then on GitHub
<!-- SECTION:PLAN:END -->
