---
title: A called off booking no longer counts against the limit
state: active
---
A booking that has been withdrawn must not count towards the number of open bookings a customer may hold.

## Scenario: Room under the limit again
- **Given** a customer with five open bookings
- **When** the customer withdraws one of them
- **Then** another course can be booked
