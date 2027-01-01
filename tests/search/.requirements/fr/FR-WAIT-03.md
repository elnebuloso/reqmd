---
title: An offered place is held for 12 hours
state: active
---
A place offered to a participant on the waiting list MUST be held for 12 hours. After that it is offered to the next participant.

## Scenario: Offer not accepted
- **Given** a place was offered to Anna 13 hours ago
- **And** she has not accepted it
- **When** the offer check runs
- **Then** the place is offered to the next participant on the waiting list
