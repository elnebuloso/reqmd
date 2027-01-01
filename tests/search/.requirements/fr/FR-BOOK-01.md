---
title: A participant can book a course that has a free place
state: active
---
A participant MUST be able to book a course as long as it has at least one free place.

## Scenario: Last free place
- **Given** a course with a capacity of 10 has 9 confirmed bookings
- **When** Anna books the course
- **Then** her booking is accepted
- **And** the course has no free place left
