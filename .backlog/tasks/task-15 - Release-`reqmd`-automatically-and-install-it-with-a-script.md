---
id: TASK-15
title: Release `reqmd` automatically and install it with a script
status: In Progress
assignee: []
created_date: '2026-12-26T23:12:21Z'
updated_date: '2026-12-26T23:23:09Z'
field_updated_at:
  status: '2026-12-26T23:18:42.694Z'
  content: '2026-12-26T23:23:09.382Z'
labels: []
dependencies: []
priority: high
type: feature
ordinal: 15000
workflow_history:
  - at: '2026-12-26T23:12:23Z'
    status: To Do
  - at: '2026-12-26T23:18:42Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T23:20:55Z'
    checked: {ac: [4, 5]}
  - at: '2026-12-26T23:23:09Z'
    checked: {ac: [3, 6, 7]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Releases are manual work so far, and no version has a ready-made binary. semantic-release takes over, and `curl … | sh` installs `reqmd` as `latest` or in a given version.

Settled with the user:

- The repository becomes public, otherwise the download needs a token. The user switches it. Its history was searched for credentials and for names of projects that use `reqmd`, nothing was found.
- The release works like in `grimoire`: the job `release` in `.github/workflows/ci.yml` runs after `check` on a push to `main` only, `fetch-depth: 0`, one release at a time. semantic-release builds the binary in `prepareCmd` once the version is known, and attaches it to the GitHub release.
- Versions stay in major 0: `releaseRules` turn a breaking change into a minor version, with the preset `conventionalcommits` as in `agent-plugin-charter`. The start is the existing tag `v0.2.0`.
- The build gets the version from outside and `Cargo.toml` stays at `0.0.0-dev`, so no commit has to write it back.
- Only Linux x86_64 for now, linked statically with `x86_64-unknown-linux-musl`. Other systems get a clear error.
- The script replaces `make install`, also on the machine of the user.

Assumed, not confirmed by the user: the script installs to `~/.local/bin` without `sudo`, and `REQMD_INSTALL_DIR` changes that. `/usr/local/bin` comes after `~/.cargo/bin` in the `PATH` of the user, so the old binary would win there.

The commands to support:

```sh
curl -fsSL https://github.com/elnebuloso/reqmd/releases/latest/download/install.sh | sh
curl -fsSL https://github.com/elnebuloso/reqmd/releases/latest/download/install.sh | sh -s -- v0.3.0
```

Versions before the first automatic release have no binary and cannot be installed this way. The commit that adds this is a `feat`, so it triggers the first release, expected as 0.3.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A push to `main` with a `feat` or `fix` creates a GitHub release after lint and tests passed, any other push creates none
- [ ] #2 A breaking change raises the minor version, never to 1.0.0
- [x] #3 The release holds the static Linux x86_64 binary, its checksum and `install.sh`, and nothing is published if `reqmd --version` does not report the new version
- [x] #4 `install.sh` runs with a plain `sh` and installs `latest` or a given version
- [x] #5 A wrong checksum, an unknown version or another system ends with a clear error and leaves an installed `reqmd` untouched, covered by tests in `make test`
- [x] #6 `make install` is gone, and `README.md` and `AGENTS.md` describe the new way
- [x] #7 On the machine of the user `reqmd` comes from the script, and the old binary in `~/.cargo/bin` is removed
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Version 0.3.0 is the first automatic release. `latest` and `v0.3.0` were installed from GitHub without a login, `v0.2.0` ended with a clear error. A push with only `docs` still has to show that it releases nothing.
<!-- SECTION:NOTES:END -->
