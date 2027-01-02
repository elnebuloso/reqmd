---
title: A missing basic course is offered
state: active
---
When a participant lacks the basic course for an advanced course, the system MUST display the upcoming dates of that basic course.

## Scenario: Advanced course without basic course
- **Given** a participant has not attended the basic sewing course
- **When** the participant tries to book the advanced sewing course
- **Then** the booking is refused
- **And** the upcoming dates of the basic sewing course are displayed
