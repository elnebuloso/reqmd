---
title: A parent can call off the booking of a child
state: active
---
A parent shall be able to withdraw the booking of a child that is registered on their account.

## Scenario: Parent withdraws a child
- **Given** a parent with a child booked on a course that starts in five days
- **When** the parent calls off the booking of the child
- **Then** the booking is cancelled and the parent receives the confirmation
