---
title: A fourth waiting list leads to a choice
state: active
---
A participant who is on 3 waiting lists and wishes to join another MUST be shown the 3 current entries with the option to leave one of them.

## Scenario: Attempt to join a fourth list
- **Given** a participant is on 3 waiting lists
- **When** the participant tries to join another one
- **Then** the 3 entries are displayed
- **And** each of them can be left
