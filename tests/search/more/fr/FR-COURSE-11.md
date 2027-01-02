---
title: No session falls on a public holiday
state: active
---
If a date is a public holiday in the calendar of the school, the system MUST NOT accept a session on it. If the organiser creates weekly sessions, the holiday week is skipped and the series ends one week later, so that the number of sessions stays the same.

## Scenario: Weekly series across a holiday
- **Given** a weekly series of 6 sessions
- **And** the third week falls on a public holiday
- **When** the organiser creates the sessions
- **Then** 6 sessions are stored and the last one is a week later
