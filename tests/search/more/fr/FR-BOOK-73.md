---
title: The old place is kept until the move is complete
state: active
---
When a booking is moved, the place on the original date MUST NOT be released before the place on the new date is secured. Otherwise a participant could lose both places if somebody else is faster. The release and the new reservation therefore belong to the same operation. An interrupted move leaves the booking as it was.

## Scenario: New date fills up during the move
- **Given** a participant holds a confirmed booking for the date in March
- **And** the date in April has one free place
- **When** another participant takes the place in April before the move is complete
- **Then** the participant still holds the booking for March
