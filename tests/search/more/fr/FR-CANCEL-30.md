---
title: The deadline runs in the local time of the school
state: active
---
Deadlines for calling off must be calculated in the local time of the school, also across a change to or from summer time.

## Scenario: Night of the clock change
- **Given** a course that starts the morning after the clocks have been moved forward
- **When** the deadline for calling off is calculated
- **Then** it lies exactly 24 real hours before the start
