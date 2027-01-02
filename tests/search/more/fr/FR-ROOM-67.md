---
title: One venue for the whole series is suggested first
state: active
---
When a venue is needed for a course series, the system first suggests venues that are free for every session. People get lost if they have to go somewhere else each week. Venues that are free only for some of the sessions come after that, with the number of sessions that fit. The organiser can pick a different venue for each session if nothing else works.

## Scenario: A language course with ten sessions
- **Given** the blue classroom is free for all 10 sessions of a series
- **And** the green classroom is free for 8 of them
- **When** the organiser looks for a venue for the series
- **Then** the blue classroom is listed before the green one
