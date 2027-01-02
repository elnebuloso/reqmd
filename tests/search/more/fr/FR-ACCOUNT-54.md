---
title: A child with open bookings cannot be removed
state: active
---
Parents cannot remove a child from their account while the child has a booking for a course that has not ended. The place and the money would otherwise belong to nobody.

## Scenario: A course is still ahead
- **Given** a child has a booking for a course that has not ended
- **When** the parent tries to remove the child
- **Then** the child stays on the account
