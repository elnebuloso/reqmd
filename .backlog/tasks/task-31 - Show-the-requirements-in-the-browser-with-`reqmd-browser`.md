---
id: TASK-31
title: Show the requirements in the browser with `reqmd browser`
status: Done
assignee: []
created_date: '2027-01-02T01:20:56Z'
updated_date: '2027-01-02T01:40:27Z'
field_updated_at:
  content: '2027-01-02T01:40:27.471Z'
  status: '2027-01-02T01:40:27.471Z'
labels: []
dependencies: []
priority: medium
type: feature
ordinal: 31000
workflow_history:
  - at: '2027-01-02T01:20:58Z'
    status: In Progress
  - at: '2027-01-02T01:25:33Z'
    checked: {ac: [1]}
  - at: '2027-01-02T01:31:38Z'
    checked: {ac: [2, 3, 4, 5, 6, 7, 8, 9]}
  - at: '2027-01-02T01:40:27Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
People can read the rules only in the terminal or file by file. `reqmd browser` serves a read-only page on this machine with all rules, a search and filters. It behaves like `reel browser`, on a port of its own.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The user has chosen one of several layouts
- [x] #2 `reqmd browser [PATH]` prints the address, opens no browser, writes nothing and ends with 0 on Ctrl-C
- [x] #3 If port 7376 is in use, it offers the next free one, without a terminal it fails and names the command
- [x] #4 Only this machine can read the page, unless `--host` lets in the network, which is warned about
- [x] #5 The page searches ID, title, text, rationale and tags, and filters by state, domain, kind and tag
- [x] #6 A rule shows its text, scenarios and relations from both sides, and IDs are links
- [x] #7 The page shows what `reqmd check` reports
- [x] #8 View, filters and rule are in the address, and the page works narrow, dark and with the keyboard
- [x] #9 `README.md` and `src/agent-instructions.md` describe the command
- [x] #10 The page is dark unless the user switches to light, and the browser remembers the choice
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Layout drafts A (list and detail), B (reading book) and C (overview first) are on a private design canvas: https://claude.ai/artifact/AGGaPe8b4TPTRfReFqttrH. The page is built after the user has chosen one.

The user chose C, overview first.

Server in `src/browser.rs`, page in `src/browser/`. Checked in a real browser with 1000 rules: search, filters, links, back button, narrow, dark, keyboard. Waits for the user's go before the push, as that is the release.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`reqmd browser` serves an overview, a list with search and filters, and each rule with its relations. It only reads, is dark by default and offers the next free port. Checked with unit tests, tests of the real program and by hand in Chromium; Firefox and Safari were not tried.
<!-- SECTION:FINAL_SUMMARY:END -->
