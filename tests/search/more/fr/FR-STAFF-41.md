---
title: A day off on a teaching day is pointed out
state: active
---
A teacher who enters a day off for a day on which they already have a course is shown the course and the number of its participants. The organiser gets a message at the same time and can look for somebody else.

## Scenario: A day off clashes with a course
- **Given** a teacher has a course with 9 participants on 12 May
- **When** the teacher enters 12 May as a day off
- **Then** the course and the 9 participants are shown to the teacher
- **And** the organiser gets a message
