---
title: A new date set by the organiser is not a move by the participant
state: active
---
When the organiser changes the date of a course, this MUST NOT count as the single move that a participant is entitled to.

## Scenario: Move after a change by the organiser
- **Given** a participant has never moved their booking
- **And** the organiser has changed the date of the course by one week
- **When** the participant moves the booking to another date with a free place
- **Then** the move is accepted
