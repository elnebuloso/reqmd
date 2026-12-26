---
id: TASK-2
title: Set up the Rust project with build, tests and local installation
status: To Do
assignee: []
created_date: '2026-12-26T19:25:08Z'
labels: []
milestone: m-0
dependencies: []
priority: high
type: chore
ordinal: 2000
workflow_history:
  - at: '2026-12-26T19:25:10Z'
    status: To Do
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
