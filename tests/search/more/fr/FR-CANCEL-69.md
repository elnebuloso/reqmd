---
title: The office is warned about a course with few bookings
state: active
---
The office must be warned 7 days before the start of a course that has fewer than 4 confirmed bookings, so that it has time to advertise the course before the decision falls due.

## Scenario: Warning for a thin course
- **Given** a course with two confirmed bookings that starts in 7 days
- **When** the daily check runs
- **Then** the office receives a warning naming the course and the number of bookings
