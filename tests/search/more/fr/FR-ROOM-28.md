---
title: A replacement venue is suggested for each affected course
state: active
---
When a venue is closed, the system suggests another venue for every course that was planned there. Only venues that are free at that time and have at least as many seats as the capacity of the course are suggested.

## Scenario: The workshop has a burst pipe
- **Given** a course with a capacity of 12 is planned in the workshop on Friday
- **And** the seminar room has 14 seats and is free at that time
- **When** the workshop is closed from Thursday to Sunday
- **Then** the seminar room is suggested for the course
