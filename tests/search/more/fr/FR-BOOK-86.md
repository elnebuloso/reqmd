---
title: A course series counts as one booking
state: active
---
A course series MUST be counted as a single booking towards the limit of open bookings, regardless of the number of its sessions.

## Scenario: Series and limit
- **Given** a participant without a season pass holds 4 open bookings
- **When** the participant books a series of 10 sessions
- **Then** the participant holds 5 open bookings
