---
title: Overdue instalments block new bookings
state: active
---
A customer with an instalment that is more than 30 days overdue must not make new bookings until it has been received.

## Scenario: Blocked after a long delay
- **Given** a customer whose instalment has been overdue for 31 days
- **When** the customer tries to book another course
- **Then** the booking is refused and the open amount due is shown
