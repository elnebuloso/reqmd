---
title: A leaked link can be replaced
state: active
---
The organiser MUST be able to replace the join link of a course. The old link stops working immediately and confirmed participants are sent the new one.

## Scenario: Replacing a leaked link
- **Given** an online course with 8 confirmed bookings
- **When** the organiser replaces the join link
- **Then** the old link fails and 8 participants get the new one
