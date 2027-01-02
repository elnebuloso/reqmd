---
title: Sessions of one course do not overlap
state: active
---
If two sessions of the same course overlap, the system MUST reject the second one. This also applies when a single session is moved later.

## Scenario: Moved session collides
- **Given** a course with sessions on Monday and Tuesday
- **When** the organiser moves the Tuesday session onto the Monday session
- **Then** the change is rejected
