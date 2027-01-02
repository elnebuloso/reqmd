---
title: Rights of a pass end with its last day
state: active
---
If the end date of a pass has passed, the system MUST apply the rules for participants without a pass to every new booking and refuse it while the limit for them is reached.

## Scenario: Booking after the pass ended
- **Given** a pass that ended yesterday and 6 open bookings
- **When** the participant tries to book another course
- **Then** the booking is refused
