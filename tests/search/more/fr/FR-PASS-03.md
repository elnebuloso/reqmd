---
title: A season pass is personal
state: active
---
A season pass MUST name exactly one participant, and only bookings for this participant get its rights. A parent who buys a pass for a child does not get these rights for their own bookings.

## Scenario: Parent books with the pass of a child
- **Given** a child has a season pass and the parent has none
- **When** the parent books a course for themself 9 weeks ahead
- **Then** the system refuses the booking
