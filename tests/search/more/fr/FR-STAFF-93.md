---
title: Trainers are told about few bookings
state: active
---
If a course has fewer than 4 confirmed bookings 7 days before it starts, its trainer gets a message that it may not take place.

## Scenario: Three bookings one week ahead
- **Given** a course has 3 confirmed bookings
- **When** it is 7 days before the start
- **Then** the trainer is told that the course may not take place
