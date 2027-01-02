---
title: Booking closes two hours before the course starts
state: active
---
A course MUST NOT accept bookings later than 2 hours before it starts.

## Scenario: Too late
- **Given** a course starts in 90 minutes
- **And** it has free places
- **When** Ben books the course
- **Then** the booking is refused
