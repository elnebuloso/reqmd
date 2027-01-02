---
title: The last place is never given to two participants
state: active
relations:
  uses: [FR-BOOK-02]
---
The system MUST NOT confirm more bookings for a course than its capacity, even when several participants book at the same moment.

## Scenario: Two bookings at the same moment
- **Given** a course has exactly one free place
- **When** Anna and Ben book the course at the same moment
- **Then** exactly one of the two bookings is accepted
