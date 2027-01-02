---
title: A late cancellation is not refunded
state: active
tags: [refund]
---
A cancellation later than 24 hours before the course starts MUST NOT be refunded.

## Scenario: Cancelled too late
- **Given** Ben has a confirmed booking for a course that starts in 10 hours
- **When** he cancels the booking
- **Then** the booking is cancelled
- **And** he is refunded nothing
