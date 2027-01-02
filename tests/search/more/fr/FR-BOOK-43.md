---
title: The participant learns of a full course before paying
state: active
---
If the last place is taken while a participant is still entering data, the system MUST inform the participant before a payment is requested. The loss of the place is unpleasant, but a payment for a place that no longer exists would be worse.

## Scenario: Course fills up during data entry
- **Given** a participant is entering data for a course with one free place
- **And** another participant takes that place
- **When** the first participant submits the booking
- **Then** the system states that the course is full
- **And** no payment is requested
