---
title: A booking can be cancelled free of charge up to 24 hours before the course
state: active
tags: [refund]
---
A participant MUST be able to cancel a booking free of charge up to 24 hours before the course starts.

## Scenario: Cancelled in time
- **Given** Anna has a confirmed booking for a course that starts in 30 hours
- **When** she cancels the booking
- **Then** the booking is cancelled
- **And** she is refunded the full price
