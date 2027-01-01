---
title: A participant cannot book the same course twice
state: active
---
A participant MUST NOT hold more than one booking for the same course.

## Scenario: Second booking for the same course
- **Given** Anna has a booking for a course
- **When** she books the same course again
- **Then** the second booking is refused
