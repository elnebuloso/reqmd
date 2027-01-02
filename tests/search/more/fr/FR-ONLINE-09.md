---
title: A cancelled booking loses access at once
state: active
---
If a booking for an online course is cancelled, the system MUST remove the access of that participant within 1 minute.

## Scenario: Cancelled shortly before a session
- **Given** a confirmed booking for an online course
- **When** the booking is cancelled
- **Then** the join link no longer lets this participant in after 1 minute
