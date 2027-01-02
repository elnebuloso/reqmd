---
title: A course with bookable places takes no waiting participants
state: active
---
A participant MUST NOT join the waiting list of a course that has a place open to everyone. The system leads the participant to the booking instead.

## Scenario: Free place available
- **Given** a course has 2 places that anyone can book
- **When** a participant opens the course page
- **Then** the booking is offered
- **And** joining the waiting list is not offered
